import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { readFile, realpath, stat } from 'node:fs/promises';
import { extname, resolve, sep } from 'node:path';
import { chromium } from 'playwright-core';
import { verifyFunction } from './verified-functions.mjs';

const [name, bundle] = process.argv.slice(2);
const matrix = JSON.parse(await readFile(new URL('../gen-web-family.json', import.meta.url), 'utf8'));
const row = matrix[name];
assert.ok(bundle && row?.canvas, 'Usage: node smoke.mjs GenDeck path/to/web-dist');
const root = await realpath(bundle);
const mount = `/-GEN-Engineering-Suite/apps/${name}/`;
const host = 'http://127.0.0.1';
const contentTypes = {
  '.html':'text/html; charset=utf-8','.js':'text/javascript','.mjs':'text/javascript',
  '.json':'application/json','.css':'text/css','.wasm':'application/wasm',
  '.png':'image/png','.svg':'image/svg+xml','.ico':'image/x-icon',
  '.webmanifest':'application/manifest+json',
};
const server = createServer(async (req,res)=>{
  try {
    const url = new URL(req.url,host);
    assert.ok(url.pathname.startsWith(mount), 'prefix');
    const suffix=decodeURIComponent(url.pathname.slice(mount.length));
    const file=await realpath(resolve(root,suffix || 'index.html'));
    assert.ok(file.startsWith(root+sep) && (await stat(file)).isFile(), 'file');
    res.writeHead(200,{'Content-Type':contentTypes[extname(file)] ?? 'application/octet-stream'});
    res.end(await readFile(file));
  } catch {
    if(!res.headersSent) res.statusCode=404;
    res.end();
  }
});
await new Promise(ready => server.listen(0,'127.0.0.1',ready));
const origin=`${host}:${server.address().port}`;
let browser;
try {
  assert.ok(process.env.CHROME_BIN,'Point CHROME_BIN at a local Chromium executable');
  browser=await chromium.launch({executablePath:process.env.CHROME_BIN,args:[
    '--enable-unsafe-swiftshader','--use-angle=swiftshader','--disable-dev-shm-usage',
  ]});
  const result=[];
  const highDpiApp = ['GenGrid','GenAnything'].includes(name);
  for(const viewport of [{width:1280,height:800},highDpiApp?{width:393,height:659}:{width:390,height:844}]){
    const hasTouch=viewport.width<500;
    const highDpi=hasTouch&&highDpiApp;
    const context=await browser.newContext({viewport,hasTouch,...(highDpi?{isMobile:true,deviceScaleFactor:3}:{})});
    const page=await context.newPage();
    const errors=[], wasm=[], failed=[], external=[];
    await page.route('**/*',route=>{
      const url=new URL(route.request().url());
      if(url.origin===origin||!['https:','http:'].includes(url.protocol)) return route.continue();
      external.push(url.origin);
      return route.abort();
    });
    page.on('response',resp=>{
      const url=new URL(resp.url());
      if(url.origin===origin&&!resp.ok()) failed.push(`${resp.status()} ${url.pathname}`);
      if(url.origin===origin&&resp.ok()&&url.pathname.endsWith('.wasm')) wasm.push(url.pathname);
    });
    page.on('pageerror',err=>errors.push(err.message));
    page.on('console',msg=>{
      if(msg.type()==='error' && !/net::ERR_BLOCKED_BY_CLIENT/.test(msg.text())) errors.push(msg.text());
    });
    try {
      const first=await page.goto(origin+mount);
      assert.equal(first.status(),200);
      const canvasSelector=[...new Set([row.canvas,row.legacyCanvas].filter(Boolean))].join(',');
      const canvas=page.locator(canvasSelector);
      await canvas.waitFor({state:'visible',timeout:120_000});
      const loaders=[...new Set([row.loading,row.legacyLoading].filter(Boolean))];
      await Promise.all(loaders.map(selector=>page.locator(selector).waitFor({state:'hidden',timeout:120_000})));
      await page.waitForFunction(selector=>{
        const el=document.querySelector(selector);
        return el?.width>300 && el?.height>300;
      },canvasSelector,{timeout:60_000});
      if (highDpi) {
        await page.waitForFunction(selector=>{
          const el=document.querySelector(selector);
          const css=el?.getBoundingClientRect();
          return css && devicePixelRatio===3 &&
            el.width===Math.round(css.width*devicePixelRatio) &&
            el.height===Math.round(css.height*devicePixelRatio);
        },canvasSelector,{timeout:10_000});
      }
      const screenshot=await canvas.screenshot();
      assert.ok(screenshot.length>1500,'Canvas did not paint a useful image');
      assert.ok(wasm.length>0,'No real browser WASM request succeeded');
      let edit;
      if(name==='GenDeck') {
        await page.waitForFunction(()=>typeof (window.gendeck??window.deckcraft)?.execute==='function',null,{timeout:60_000});
        edit=await page.evaluate(async ()=>{
          const app=window.gendeck??window.deckcraft;
          const before=(await app.docInspect()).slides.length;
          await app.execute('slide.new',{layout:'titleOnly',title:'GEN browser verification'});
          const updated=(await app.docInspect()).slides;
          return {before,after:updated.length,hasTitle:updated.some(slide=>slide.title==='GEN browser verification')};
        });
        assert.ok(Number.isInteger(edit.before));
        assert.equal(edit.after,edit.before+1,'the editor must create a real slide');
        assert.equal(edit.hasTitle,true,'the new slide must contain the supplied title');
      }
      if (['GenGrid','GenAnything'].includes(name)) {
        edit = await verifyFunction({name,page,canvas,hasTouch:viewport.width<500});
      }
      assert.deepEqual(errors,[]);
      assert.deepEqual(failed,[]);
      if (name==='GenAnything') assert.deepEqual(external,[],'local file must not cause network requests');
      result.push({viewport,wasmRequests:wasm.length,blockedExternalOrigins:[...new Set(external)],screenshotBytes:screenshot.length,edit});
    } catch (error) {
      console.error(JSON.stringify({name,viewport,wasm,errors,failed,external}));
      throw error;
    } finally {await context.close();}
  }
  console.log(JSON.stringify({name,result}));
} finally {
  await browser?.close();
  await new Promise(done=>server.close(done));
}
