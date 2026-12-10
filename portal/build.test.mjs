import { test } from 'node:test';
import assert from 'node:assert/strict';
import { runInNewContext } from 'node:vm';
import { execFile } from 'node:child_process';
import { promisify } from 'node:util';
import { cp, mkdir, mkdtemp, readFile, readdir, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const cli = promisify(execFile);
const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.dirname(here);
const readJson = async p => JSON.parse(await readFile(p,'utf8'));

test('build emits matching catalog, app manifest and versioned offline shell', async t => {
  const dir=await mkdtemp(path.join(tmpdir(),'gen-portal-test-'));
  t.after(() => rm(dir,{recursive:true,force:true}));
  await cli(process.execPath,[path.join(here,'build.mjs'),dir]);
  const catalog=await readJson(path.join(dir,'catalog.json'));
  const suite=await readJson(path.join(root,'suite.json'));
  assert.deepEqual(catalog.map(x=>x.name),suite.map(x=>x.name));
  assert.equal(new Set(catalog.map(x=>x.name)).size,catalog.length);
  assert.ok(catalog.every(x=>!x.webUrl));
  assert.ok(catalog.every((x,i)=>x.provenance.endsWith(suite[i].revision)));
  const manifest=await readJson(path.join(dir,'manifest.webmanifest'));
  const base='https://genocide12.github.io/-GEN-Engineering-Suite/';
  for(const key of ['scope','start_url','id']) assert.equal(new URL(manifest[key],base).href,base);
  for(const icon of manifest.icons){
    const data=await readFile(path.join(dir,icon.src));
    assert.equal(data.subarray(1,4).toString(),'PNG');
    assert.equal(icon.sizes,`${data.readUInt32BE(16)}x${data.readUInt32BE(20)}`);
  }
  const worker=await readFile(path.join(dir,'sw.js'),'utf8');
  assert.match(worker,/const cacheName=prefix\+'[a-f0-9]{20}'/);
  const files=JSON.parse(/^const assets=(.*);$/m.exec(worker)[1]);
  await Promise.all(files.filter(x=>x!=='./').map(x=>readFile(path.join(dir,x))));
  assert.ok(files.includes('./catalog.json') && files.includes('./licenses.html'));
  assert.ok(!files.some(x=>x.startsWith('./apps/')));
});

test('web assets are explicit and a missing distribution prevents deployment', async t=>{
  const dir=await mkdtemp(path.join(tmpdir(),'gen-web-fixture-'));
  t.after(() => rm(dir,{recursive:true,force:true}));
  await cp(here,path.join(dir,'portal'),{recursive:true});
  await cp(path.join(root,'suite.json'),path.join(dir,'suite.json'));
  const build=path.join(dir,'portal','build.mjs');
  await assert.rejects(cli(process.execPath,[build,path.join(dir,'missing'),'--web=GenCAD']),/Missing reviewed web build/);
  const app=path.join(dir,'web-dist','GenCAD');
  await mkdir(app,{recursive:true});
  await writeFile(path.join(app,'index.html'),'<!doctype html><title>Synthetic fixture only</title>');
  await cli(process.execPath,[build,path.join(dir,'out'),'--web=GenCAD']);
  const catalog=await readJson(path.join(dir,'out','catalog.json'));
  assert.equal(catalog.find(x=>x.name==='GenCAD').webUrl,'./apps/GenCAD/');
  assert.deepEqual(await readdir(path.join(dir,'out','apps')),['GenCAD']);
});

test('worker activates only after the new catalog is cached and leaves editors alone', async()=>{
  const worker=await readFile(path.join(here,'sw.js'),'utf8');
  const code=worker.replace('/*__GEN_SHELL_ASSETS__*/[]','["./","./catalog.json"]');
  const handlers={};
  const scope='https://launcher.test/';
  let skipCount=0;
  let resolvePrime;
  const primed=new Promise(resolve=>{resolvePrime=resolve;});
  const self={registration:{scope},addEventListener:(name,fn)=>{handlers[name]=fn;},skipWaiting:async()=>{skipCount++;}};
  runInNewContext(code,{self,URL,Request,caches:{open:async()=>({addAll:async()=>primed})}});
  let installed;
  handlers.install({waitUntil(promise){installed=promise;}});
  await Promise.resolve();
  assert.equal(skipCount,0,'must not activate a half-cached launcher');
  resolvePrime();
  await installed;
  assert.equal(skipCount,1,'an already installed client should not block an update');
  handlers.fetch({request:new Request(scope+'apps/GenCAD/data.wasm'),respondWith(){assert.fail('worker must not intercept an editor asset');}});
});
