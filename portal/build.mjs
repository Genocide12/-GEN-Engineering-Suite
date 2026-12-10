import { cp, mkdir, readFile, readdir, stat, writeFile } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.dirname(here);
const output = path.resolve(process.argv[2] ?? path.join(root, 'dist', 'portal'));
if (output === here || here.startsWith(output + path.sep) || output.startsWith(here + path.sep)) {
  throw new Error('Build into a separate output directory');
}
const readJson = async p => JSON.parse(await readFile(p, 'utf8'));
const suite = await readJson(path.join(root, 'suite.json'));
const metadata = await readJson(path.join(here, 'app-meta.json'));
const repo = 'https://github.com/Genocide12/-GEN-Engineering-Suite';
const names = new Set(suite.map(a => a.name));
const selectedWeb = new Set(process.argv.slice(3).map(arg => {
  const match = /^--web=(Gen[A-Za-z]+)$/.exec(arg);
  if (!match || !names.has(match[1])) throw new Error('Unknown web selection: ' + arg);
  return match[1];
}));
if (names.size !== suite.length || Object.keys(metadata).some(name => !names.has(name))) {
  throw new Error('Duplicate or unmatched catalog entries');
}

const fileExists = async p => (await stat(p).catch(e => {
  if (e.code !== 'ENOENT') throw e;
}))?.isFile() === true;
await mkdir(output, {recursive:true});
if ((await readdir(output)).length !== 0) throw new Error('Portal output must be empty');
for (const name of ['index.html','styles.css','app.js','licenses.html','manifest.webmanifest','icon.svg','icons']) {
  await cp(path.join(here,name), path.join(output,name), {recursive:true});
}

const apps = [];
for (const a of suite) {
  if (!/^Gen[A-Za-z]+$/.test(a.name) || !/^[\w.-]+\/[\w.-]+$/.test(a.upstream) ||
      !/^[0-9a-f]{40}$/.test(a.revision) || !metadata[a.name]?.label) {
    throw new Error('Invalid or incomplete app metadata: ' + a.name);
  }
  const m = metadata[a.name];
  const local = path.join(root,'apps',a.name);
  // Presence of a build definition is not proof of completeness or usability.
  const sourcePresent = (await Promise.all(
    ['Cargo.toml','package.json','CMakeLists.txt','pyproject.toml'].map(n => fileExists(path.join(local,n)))
  )).some(Boolean);
  const app = {
    name:a.name, label:m.label, target:m.target ?? '', sourcePresent,
    provenance:'https://github.com/' + a.upstream + '/tree/' + a.revision,
    ...(sourcePresent && {sourceUrl:repo + '/tree/main/apps/' + a.name}),
  };
  if (m.nativeRelease) {
    const url = new URL(m.nativeRelease);
    if (url.protocol !== 'https:' || url.origin !== 'https://github.com' || url.username || url.password ||
        !url.pathname.toLowerCase().startsWith('/genocide12/-gen-engineering-suite/releases/')) {
      throw new Error('Native releases must use a reviewed GEN Suite release URL');
    }
    app.nativeRelease = url.href;
  }
  // An installed catalog is never a substitute for an app build: the deploy job
  // must explicitly place each independently tested browser distribution here.
  if (selectedWeb.has(a.name)) {
    const webSource = path.join(root,'web-dist',a.name);
    if (!await fileExists(path.join(webSource,'index.html'))) throw new Error('Missing reviewed web build: ' + a.name);
    await cp(webSource,path.join(output,'apps',a.name),{recursive:true});
    app.webUrl = './apps/' + a.name + '/';
  }
  apps.push(app);
}
const data = JSON.stringify(apps,null,2) + '\n';
await writeFile(path.join(output,'catalog.json'), data);
const shell = ['./','./index.html','./styles.css','./app.js','./catalog.json','./licenses.html','./manifest.webmanifest',
  './icon.svg','./icons/gen-192.png','./icons/gen-512.png','./icons/gen-maskable-512.png','./icons/apple-touch-icon.png'];
const worker = await readFile(path.join(here,'sw.js'),'utf8');
const hash = createHash('sha256').update(worker);
for (const file of shell.slice(1)) hash.update(await readFile(path.join(output,file)));
await writeFile(path.join(output,'sw.js'),worker
  .replace('__GEN_BUILD_VERSION__',hash.digest('hex').slice(0,20))
  .replace('/*__GEN_SHELL_ASSETS__*/[]',JSON.stringify(shell)));
await writeFile(path.join(output,'.nojekyll'),'');
console.log(`Portal assembled: ${apps.length} apps · ${apps.filter(a=>a.sourcePresent).length} source folders · ${apps.filter(a=>a.webUrl).length} browser builds · ${apps.filter(a=>a.nativeRelease).length} desktop releases`);
