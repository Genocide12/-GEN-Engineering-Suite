import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { createReadStream } from 'node:fs';
import { readFile, realpath, stat } from 'node:fs/promises';
import { extname, resolve, sep } from 'node:path';
import { chromium } from 'playwright-core';

// GenPhoto local import → Invert → save → reopen; no app-specific test API.
const name = 'GenPhoto';
const bundle = process.argv[2];
assert.ok(bundle,'Usage: node genphoto-edit.mjs path/to/web-dist');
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
    let file;
    try {
      file=await realpath(resolve(root,suffix || 'index.html'));
    } catch (error) {
      // GenPhoto explicitly treats absent served fonts as normal. Model a host
      // with zero optional fonts without suppressing any failed asset request.
      if (name==='GenPhoto' && url.pathname===mount+'fonts/manifest.txt' && error.code==='ENOENT') {
        res.writeHead(204,{'Content-Type':'text/plain; charset=utf-8'});
        res.end();
        return;
      }
      throw error;
    }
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

const original = [[208,32,64],[61,99,211]];
const inverted = original.map(rgb=>rgb.map(c=>255-c));
const width=48,height=32;

async function drop(page, data, mime, filename) {
  await page.evaluate(async opts=>{
    let file;
    if (opts.data) {
      const bytes=Uint8Array.from(atob(opts.data),c=>c.charCodeAt(0));
      file=new File([bytes],opts.filename,{type:opts.mime});
    } else {
      const fixture=document.createElement('canvas');
      fixture.width=opts.width;fixture.height=opts.height;
      const ctx=fixture.getContext('2d');
      opts.colors.forEach((rgba,i)=>{
        ctx.fillStyle='rgb('+rgba.join(',')+')';
        ctx.fillRect(i*opts.width/2,0,opts.width/2,opts.height);
      });
      const blob=await new Promise(r=>fixture.toBlob(r,'image/png'));
      file=new File([blob],opts.filename,{type:opts.mime});
    }
    const canvas=document.querySelector('#genphoto_canvas');
    const box=canvas.getBoundingClientRect();
    const dataTransfer=new DataTransfer();
    dataTransfer.items.add(file);
    // Browser file-drop event, no direct app state injection.
    canvas.dispatchEvent(new DragEvent('drop',{bubbles:true,cancelable:true,dataTransfer,clientX:box.left+box.width/2,clientY:box.top+box.height/2}));
  },{data,mime,filename,width,height,colors:original});
}

async function colorsOnScreen(page, colors) {
  const selector='#genphoto_canvas';
  const until=Date.now()+25_000;
  let counts=[];
  do {
    const png=(await page.locator(selector).screenshot()).toString('base64');
    counts=await page.evaluate(async ({png,colors})=>{
      const bytes=Uint8Array.from(atob(png),c=>c.charCodeAt(0));
      const bitmap=await createImageBitmap(new Blob([bytes],{type:'image/png'}));
      const canvas=document.createElement('canvas');
      canvas.width=bitmap.width;canvas.height=bitmap.height;
      const ctx=canvas.getContext('2d');
      ctx.drawImage(bitmap,0,0);
      bitmap.close();
      const p=ctx.getImageData(0,0,canvas.width,canvas.height).data;
      const counts=colors.map(()=>0);
      for(let i=0;i<p.length;i+=4) colors.forEach((rgb,j)=>{
        if(rgb.every((value,k)=>Math.abs(p[i+k]-value)<=8)) counts[j]++;
      });
      return counts;
    },{png,colors});
    if (counts.every(n=>n>=100)) return counts;
    await new Promise(r=>setTimeout(r,350));
  } while(Date.now()<until);
  assert.fail('Expected fixture colors '+JSON.stringify({counts,colors}));
}

let browser;
try {
  assert.ok(process.env.CHROME_BIN);
  browser=await chromium.launch({executablePath:process.env.CHROME_BIN,args:[
    '--enable-unsafe-swiftshader','--use-angle=swiftshader','--disable-dev-shm-usage',
  ]});
  const context=await browser.newContext({viewport:{width:1280,height:800},acceptDownloads:true});
  // Assert that no external provider is required for this exercise.
  await context.route('**/*',route=>{
    const u=new URL(route.request().url());
    return u.origin===origin||!['https:','http:'].includes(u.protocol)?route.continue():route.abort();
  });
  const errors=[];
  const open=async ()=>{
    const p=await context.newPage();
    p.on('pageerror',e=>errors.push(e.message));
    const r=await p.goto(origin+mount);
    assert.equal(r.status(),200);
    await p.locator('#genphoto_loading').waitFor({state:'hidden',timeout:120_000});
    await p.locator('#genphoto_canvas').waitFor({state:'visible'});
    return p;
  };
  const page=await open();
  await drop(page,null,'image/png','GenPhoto synthetic.png');
  const before=await colorsOnScreen(page,original);
  // GenPhoto's Image > Adjustments > Invert is the primary-modifier I chord.
  await page.locator('#genphoto_canvas').focus();
  await page.keyboard.press('Control+i');
  const after=await colorsOnScreen(page,inverted);
  // Save As uses the original web shell's download handling. No disk-backed path
  // is attached to the imported PNG, so GenPhoto suggests PSD for this new doc.
  const [download]=await Promise.all([
    page.waitForEvent('download',{timeout:30_000}),
    page.keyboard.press('Control+Shift+s'),
  ]);
  assert.match(download.suggestedFilename(),/\.psd$/i);
  const chunks=[];
  for await (const chunk of createReadStream(await download.path())) chunks.push(chunk);
  const psd=Buffer.concat(chunks);
  assert.equal(psd.toString('ascii',0,4),'8BPS');
  assert.equal(psd.readUInt32BE(14),height);
  assert.equal(psd.readUInt32BE(18),width);
  const reopened=await open();
  await drop(reopened,psd.toString('base64'),'image/vnd.adobe.photoshop','GenPhoto roundtrip.psd');
  const roundtrip=await colorsOnScreen(reopened,inverted);
  assert.deepEqual(errors,[]);
  console.log(JSON.stringify({name,before,after,roundtrip,download:download.suggestedFilename(),bytes:psd.length}));
} finally {
  await browser?.close();
  await new Promise(done=>server.close(done));
}
