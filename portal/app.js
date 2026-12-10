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
  const cards=matches.map(app=>{
    const card=element('article','','app');
    const heading=element('h3');
    if(app.webUrl){
      heading.append(link(app.name,app.webUrl));
      card.classList.add('launchable');
      card.style.cursor='pointer';
      card.addEventListener('click',event=>{
        if(!event.target.closest('a,button,input,select,textarea') && !window.getSelection()?.toString()) location.assign(app.webUrl);
      });
    } else heading.textContent=app.name;
    card.append(heading,element('p',app.label));
    if(app.webUrl) card.append(link('Открыть в браузере',app.webUrl,true));
    else card.append(element('p','Веб-сборка не опубликована','status'));
    if(app.nativeRelease) card.append(link('Скачать настольную сборку',app.nativeRelease,true));
    else card.append(element('p',app.target ? `Целевая платформа: ${app.target}. Сборка не опубликована.` : 'Настольная сборка не опубликована','status'));
    if(app.sourceUrl) card.append(link('Исходники в GEN Suite',app.sourceUrl));
    card.append(link('Исходная ревизия проекта',app.provenance));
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
  navigator.serviceWorker.register('./sw.js').catch(error=>console.warn('Portal offline setup:',error));
}
