import assert from 'node:assert/strict';
import { createReadStream } from 'node:fs';
import { stat } from 'node:fs/promises';
import http from 'node:http';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright-core';

// Exercise the real compiled editor at a project-subpath URL, in a fresh browser session.
const repo = fileURLToPath(new URL('../..', import.meta.url));
const root = path.resolve(process.env.GENCAD_WEB_DIST ?? path.join(repo, 'apps/GenCAD/dist/web'));
const prefix = '/-GEN-Engineering-Suite/apps/GenCAD/';
const types = {'.html':'text/html; charset=utf-8','.js':'application/javascript','.wasm':'application/wasm','.css':'text/css'};
const server = http.createServer(async (req, res) => {
  const url = new URL(req.url, 'http://localhost');
  if (!url.pathname.startsWith(prefix)) { res.writeHead(404).end(); return; }
  const relative = url.pathname.slice(prefix.length) || 'index.html';
  const file = path.resolve(root, relative);
  try {
    if (!file.startsWith(root + path.sep) || !(await stat(file)).isFile()) throw new Error('not found');
    res.writeHead(200, {'Content-Type':types[path.extname(file)] ?? 'application/octet-stream'});
    createReadStream(file).on('error', () => res.destroy()).pipe(res);
  } catch { res.writeHead(404).end(); }
});
await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
let browser;
try {
  browser = await chromium.launch({
    executablePath: process.env.CHROME_BIN || undefined,
    headless: true,
    args: ['--use-angle=swiftshader','--enable-unsafe-swiftshader'],
  });
  const profiles = [
    { viewport: { width: 1280, height: 900 }, isMobile: false, hasTouch: false, deviceScaleFactor: 1 },
    { viewport: { width: 393, height: 659 }, isMobile: true, hasTouch: true, deviceScaleFactor: 3 },
  ];
  for (const profile of profiles) {
    const { viewport, hasTouch, deviceScaleFactor } = profile;
    const page = await browser.newPage(profile);
    const failures = [];
    page.on('pageerror', e => failures.push(e.message));
    page.on('response', r => {
      if (r.url().endsWith('.wasm') && (!r.ok() || r.headers()['content-type'] !== 'application/wasm')) failures.push(`WASM response ${r.status()}`);
    });
    const url = `http://127.0.0.1:${server.address().port}${prefix}?webgl`;
    assert.equal((await page.goto(url)).status(), 200);
    await page.waitForFunction(() => typeof window.gencad?.execute === 'function', null, {timeout: 90_000});
    assert(await page.locator('#gencad_canvas').isVisible(), 'expected an editor canvas');
    // Wait for eframe's resize/render signal before touching the drawing surface.
    await page.waitForFunction(({width, height}) => {
      const canvas = document.querySelector('#gencad_canvas');
      return canvas?.width === width && canvas?.height === height;
    }, {width: viewport.width * deviceScaleFactor, height: viewport.height * deviceScaleFactor});
    await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
    const readEntities = () => page.evaluate(() => window.gencad.execute('entities', {limit: 5}));
    const before = await readEntities();
    assert.equal(before.count, 0, 'a fresh drawing must start empty');

    if (hasTouch) {
      // No mode-setting call and no pre-populated storage: the Classic Draw rail must be visible
      // and functional on first open. Its first icon is LINE; these two taps are on the canvas.
      const tap = async (x, y) => {
        await page.touchscreen.tap(x, y);
        await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
      };
      await tap(18, 103);
      await tap(115, 300);
      await tap(253, 396);
      const touch = await readEntities();
      assert.equal(touch.count, 1, 'a fresh narrow profile must expose a working Classic LINE toolbar');
      assert.equal(touch.entities[0].geometry.type, 'line');
      assert.notDeepEqual(touch.entities[0].geometry.a, touch.entities[0].geometry.b);

      // Finish the running LINE with the emulated keyboard, refocus the visible command field
      // by touch, and create another line from command entry plus two touchscreen points.
      await page.keyboard.press('Escape');
      await tap(99, 611);
      await page.keyboard.type('LINE');
      await page.keyboard.press('Enter');
      await tap(115, 367);
      await tap(222, 494);
      const keyboard = await readEntities();
      assert.equal(keyboard.count, 2, 'typing LINE and tapping points must add a second entity');
      assert.equal(keyboard.entities[1].geometry.type, 'line');
      assert.notDeepEqual(keyboard.entities[1].geometry.a, keyboard.entities[1].geometry.b);
      console.log('GenCAD narrow Chromium/WebGL smoke: DPR 3, two lines via real toolbar/command input and touch');
    } else {
      await page.evaluate(() => window.gencad.execute('line', {points: [[0, 0], [10, 4]]}));
      const desktop = await readEntities();
      assert.equal(desktop.count, 1, 'desktop LINE must change the real document');
      assert.equal(desktop.entities[0].geometry.type, 'line');
      console.log('GenCAD desktop Chromium/WebGL smoke: LINE added one entity');
    }
    assert.deepEqual(failures, []);
    await page.close();
  }
} finally {
  await browser?.close();
  await new Promise(resolve => server.close(resolve));
}
