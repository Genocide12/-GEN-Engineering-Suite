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
  for (const viewport of [{ width: 1280, height: 900 }, { width: 390, height: 844 }]) {
    const page = await browser.newPage({ viewport, hasTouch: viewport.width < 600 });
    const failures = [];
    page.on('pageerror', e => failures.push(e.message));
    page.on('response', r => {
      if (r.url().endsWith('.wasm') && (!r.ok() || r.headers()['content-type'] !== 'application/wasm')) failures.push(`WASM response ${r.status()}`);
    });
    const url = `http://127.0.0.1:${server.address().port}${prefix}?webgl`;
    assert.equal((await page.goto(url)).status(), 200);
    await page.waitForFunction(() => typeof window.gencad?.execute === 'function', null, {timeout: 90_000});
    assert(await page.locator('#gencad_canvas').isVisible(), 'expected an editor canvas');
    const result = await page.evaluate(async () => {
      const cad = window.gencad;
      const before = await cad.execute('entities', {limit: 5});
      await cad.execute('line', {points: [[0, 0], [10, 4]]});
      const after = await cad.execute('entities', {limit: 5});
      return { before: before.count, after: after.count };
    });
    assert(Number.isInteger(result.before), JSON.stringify(result));
    assert.equal(result.after, result.before + 1, 'LINE must change the real document');
    assert.deepEqual(failures, []);
    console.log(`GenCAD Chromium/WebGL smoke: ${viewport.width}×${viewport.height}, LINE added one entity`);
    await page.close();
  }
} finally {
  await browser?.close();
  await new Promise(resolve => server.close(resolve));
}
