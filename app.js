'use strict';

const search = document.querySelector('#search');
const filter = document.querySelector('#filter');
const apps = document.querySelector('#apps');
const notice = document.querySelector('#notice');
const count = document.querySelector('#count');
let catalog = [];

function element(tag,text,className){
  const node=document.createElement(tag);
  if(text) node.textContent=text;
  if(className) node.className=className;
  return node;
}
function link(text,href,isAction=false){
  const node=element('a',text,isAction?'action':'');
  node.href=href;
  return node;
}
const searchKey = text => text.trim().toLocaleLowerCase('ru').replaceAll('ё','е');
function render(){
  const q=searchKey(search.value);
  const matches=catalog.filter(app=>
    searchKey(app.name+' '+app.label).includes(q) &&
    (filter.value==='all' || (filter.value==='web' && app.webUrl) || (filter.value==='native' && app.nativeRelease)));
  const paths={"GenCAD":"M5 21 12 4l7 17M8 14a7 7 0 0 0 8 0M12 2v3","GenPhoto":"M3 3h18v18H3zM3 17l5-5 5 5 3-3 5 5M16 7h.01","GenVector":"M3 3l15 5-4 6-6 4zM14 14l3 3 4-4M3 3l9 9","GenFilm":"M3 3h18v18H3zM7 3v18M17 3v18M3 8h4m-4 8h4m10-8h4m-4 8h4","GenLight":"M12 2v3m0 14v3M2 12h3m14 0h3M5 5l2 2m10 10 2 2M5 19l2-2M17 7l2-2M12 7a5 5 0 1 0 0 10 5 5 0 0 0 0-10","GenPDF":"M5 3h10l4 4v14H5zM8 10h8m-8 4h5","GenEffect":"M12 2l3 7 7 3-7 3-3 7-3-7-7-3 7-3z","GenDesign":"M3 3h18v18H3zM3 9h18M10 9v12","GenFig":"M12 12a4 4 0 1 1 4 4h-4V4h4a4 4 0 0 1 0 8H8a4 4 0 0 1 0-8h4M12 12H8a4 4 0 0 0 0 8h4z","GenWord":"M5 3h10l4 4v10M5 13V3m-2 18 2-6 8-8 3 3-8 8z","GenSound":"M3 10v4m4-8v12m5-16v20m5-16v12m4-8v4","GenDeck":"M3 3h18v14H3zM12 17v4m-4 1 4-4 4 4","GenGrid":"M3 3h18v18H3zM3 9h18M9 3v18","GenTexture":"M3 8l9-5 9 5-9 5zM3 13l9 5 9-5M3 18l9 5 9-5","GenAnything":"M8 6l-5 6 5 6m8-12 5 6-5 6m-2-15-4 18","GenSolid":"M3 7l9-5 9 5v10l-9 5-9-5zM3 7l9 5 9-5M12 12v10","GenArt":"M12 3a9 9 0 1 0 0 18h2a2 2 0 0 0 1-4c-2-2 0-4 2-4h2a2 2 0 0 0 2-2 9 9 0 0 0-9-8zM7 9h.01M12 6h.01M17 9h.01M6 14h.01"};
  const cards=matches.map(app=>{
    const card=app.webUrl?link('',app.webUrl):element('button');
    card.className='app'; card.dataset.name=app.name;
    if(!app.webUrl){card.type='button';card.addEventListener('click',()=>{
      const detail=document.querySelector('#app-detail-body');
      detail.replaceChildren(element('h2',app.name),element('p',app.label),element('p','Веб-сборка пока не опубликована.'));
      // Launcher is web-only: never send users to source repositories or installers.
      document.querySelector('#app-detail').showModal();
    });}
    const svg=document.createElementNS('http://www.w3.org/2000/svg','svg');
    for(const [k,v] of Object.entries({viewBox:'0 0 24 24',fill:'none',stroke:'currentColor','stroke-width':'1.8','stroke-linecap':'round','stroke-linejoin':'round','aria-hidden':'true'}))svg.setAttribute(k,v);
    const path=document.createElementNS(svg.namespaceURI,'path');path.setAttribute('d',paths[app.name]||'M3 3h18v18H3z');svg.append(path);
    card.append(svg,element('span',app.name));card.setAttribute('aria-label',app.name+ (app.webUrl?' — открыть':' — сведения о доступности'));
    return card;
  });
  apps.replaceChildren(...cards);
  count.textContent=`${matches.length} из ${catalog.length}`;
  notice.hidden=matches.length>0;
  if(!notice.hidden) notice.textContent='По этому запросу ничего не найдено.';
}
(async()=>{
  try{
    const response=await fetch('./catalog.json');
    if(!response.ok) throw new Error('No catalog');
    catalog=await response.json();
    if(!Array.isArray(catalog)) throw new Error('Invalid catalog');
    search.addEventListener('input',render);
    filter.addEventListener('change',render);
    render();
  } catch {
    notice.textContent='Не удалось открыть каталог. Подключитесь к сети и обновите страницу.';
  }
})();
const install=document.querySelector('#install');
let offer;
window.addEventListener('beforeinstallprompt',event=>{
  event.preventDefault();
  offer=event;
  install.hidden=false;
});
const clearInstall=()=>{offer=null; install.hidden=true;};
install.addEventListener('click',async()=>{
  if(offer) try { await offer.prompt(); } finally { clearInstall(); }
});
window.addEventListener('appinstalled',clearInstall);
if('serviceWorker' in navigator){
  const hadController=Boolean(navigator.serviceWorker.controller);
  let refreshed=false;
  navigator.serviceWorker.addEventListener('controllerchange',()=>{
    // Only the catalog loads this script. Don't reload an editor or clear saved data.
    if(hadController && !refreshed){ refreshed=true; window.location.reload(); }
  });
  navigator.serviceWorker.register('./sw.js',{updateViaCache:'none'}).catch(error=>console.warn('Portal offline setup:',error));
}
