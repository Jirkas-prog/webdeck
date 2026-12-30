
const $=q=>document.querySelector(q),app=$('#app'),modal=$('#dialog')
let config={projects:[],lang:'cs'}, selected=0, focusId=0, wide=false, timeline=false, filter='', query='', attached='', nav={}, toastTimer
const states={}, histories={}, locations={}, waiting=new Set(),refreshAfter=new Set()
let scope='head', mergeFrom='',carriedUrl='',loadedUrl=''
const t=(cs,en)=>config.lang==='en'?en:cs
const esc=x=>String(x??'').replace(/[<>"'&]/g,k=>({'<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;','&':'&amp;'}[k]))
const paths={
  fullscreen:'M9 4H4v5m11-5h5v5M4 15v5h5m6 0h5v-5',
  plus:'M5 12h14M12 5v14',minus:'M5 12h14',
  star:'m12 2.8 2.9 6 6.6.9-4.8 4.7 1.1 6.5-5.8-3.1-5.8 3.1 1.1-6.5-4.8-4.7 6.6-.9Z',
  info:'M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0M12 11v5m0-9v.4',
  camera:'M3 8a2 2 0 0 1 2-2h3l2-3h4l2 3h3a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z M16 13a4 4 0 1 1-8 0 4 4 0 1 1 8 0',
  split:'M12 2v20M9 5H3v14h6m6 0h6V5h-6M6 10l-2 2 2 2m12-4 2 2-2 2',
  pair:'M2 4h8v16H2zM14 4h8v16h-8z',
  copy:'M9 8h11v13H9zM5 16H3V3h11v2',
  add:'M12 5v14M5 12h14',play:'M6 4v16l13-8z',pause:'M6 5h4v14H6z M14 5h4v14h-4z',stop:'M5 5h14v14H5z',
  folders:'M3 7a2 2 0 0 1 2-2h5l2 3h7a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z M3 11h18',
  git:'M7 3v11m0 0a3 3 0 1 0 .01 0M17 3a3 3 0 1 0 .01 0M17 9c0 5-10 3-10 6',
  code:'M7 7l-5 5 5 5M17 7l5 5-5 5M14 4l-4 16',
  clock:'M3 4v6h6M3 10a9 9 0 1 1 1.7 7M12 7v5l3 2',
  settings:'M4 6h6m4 0h6M4 12h11m4 0h1M4 18h2m4 0h10M10 6a2 2 0 1 0 4 0 2 2 0 1 0-4 0M15 12a2 2 0 1 0 4 0 2 2 0 1 0-4 0M6 18a2 2 0 1 0 4 0 2 2 0 1 0-4 0',
  more:'M5 12h.2M12 12h.2M19 12h.2',refresh:'M20 4v6h-6M20 10a8.5 8.5 0 1 0-.5 6',
  left:'M14 5l-7 7 7 7',right:'M9 5l7 7-7 7',up:'M5 15l7-7 7 7',down:'M5 9l7 7 7-7',
  back:'M20 12H4M11 5l-7 7 7 7',mobile:'M7 3h10v18H7zM11 18h2',desktop:'M2 4h20v13H2zM12 17v4M8 21h8',
  link:'M8 6V3h12v13h-3M4 8h11v13H4z',search:'M18 10a7.5 7.5 0 1 1-15 0 7.5 7.5 0 1 1 15 0M16 16l5 5',
  close:'M6 6l12 12M6 18L18 6',home:'M3 10l9-7 9 7v10h-6v-6H9v6H3z',terminal:'M4 6l6 6-6 6M12 18h8',
  world:'M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M2 12h20M12 2c-6 6-6 14 0 20 6-6 6-14 0-20'
}
const icon=k=>`<svg aria-hidden="true" viewBox="0 0 24 24" fill="${['play','pause','stop'].includes(k)?'currentColor':'none'}" stroke="currentColor" stroke-width="${k==='more'?4:1.9}" stroke-linecap="round" stroke-linejoin="round"><path d="${paths[k]}"/></svg>`
const btn=(a,k,title,label='',attr='')=>`<button data-a="${a}" title="${esc(title)}" aria-label="${esc(title)}" ${attr}>${k?icon(k):''}${esc(label)}</button>`
const send=(action,data={})=>window.chrome.webview.postMessage({action,...data})
const project=id=>config.projects.find(p=>p.id===Number(id))
const current=()=>project(selected)
const state=id=>states[id]||{status:'off',hash:''}
const active=id=>!['off','failed'].includes(state(id).status)
const loading=id=>!['off','failed','running','paused'].includes(state(id).status)
const repo=id=>histories[id]||{commits:[]}
const words=()=>({
 off:t('Zastaveno','Stopped'),prepare:t('Příprava','Preparing'),extract:t('Načítám commit','Reading commit'),
 fetch:t('Stahuji soubory','Downloading files'),
 media:t('Připravuji média','Preparing media'),compile:t('Spouštím server','Starting server'),running:t('Běží','Running'),paused:t('Pozastaveno','Paused'),failed:t('Chyba','Failed')
})
const errorText=e=>({
  overlay:t('Ovládání náhledu se nepodařilo zobrazit.','The preview controls could not be displayed.'),
  captureFailed:t('Snímek se nepodařilo zachytit. Počkej na načtení webu a zkus to znovu.','Could not capture the viewport. Wait for the site to finish loading and try again.'),
  changesMissing:t('Seznam souborů není v místním Gitu dostupný.','The file list is unavailable in local Git.'),
  invalid:t('Zadej název, port od 1024 do 65535 a cestu začínající lomítkem.','Enter a name, a port from 1024 to 65535 and a path starting with a slash.'),
  missing:t('Projekt už v knihovně není.','This project is no longer in the library.'),
  duplicate:t('Tuto složku už máš v knihovně.','This folder is already in your library.'),
  folderMissing:t('Složka není dostupná. Zkontroluj disk nebo uprav cestu.','Folder unavailable. Check your drive or edit the path.'),
  noHistory:t('V této složce zatím není historie Git.','This folder has no Git history yet.'),
  noEntry:t('V této verzi chybí index.html. Zkontroluj složku a výchozí cestu nebo zvol jiný commit.','This version has no index.html. Check the folder and start path or choose another commit.'),
  'need-git':t('V Nastavení vyber git.exe pro načtení historie.','Select git.exe in Settings to read history.'),
  'need-node':t('V Nastavení vyber node.exe (Node.js 24 nebo novější).','Select node.exe in Settings (Node.js 24 or later).'),
  stopFirst:t('Před úpravou projekt zastav.','Stop the project before editing.'),
  deps:t('Chybí místní Vite. Ve složce projektu nejdřív nainstaluj jeho závislosti.','Local Vite is missing. Install the project dependencies first.'),
  timeout:t('Server se nespustil do čtyř minut.','Start timed out after four minutes.'),
  localOnly:t('Náhled zůstává na místním webu.','The preview stays on your local site.'),
  links:t('Tato revize obsahuje odkazy, které nelze bezpečně rozbalit.','This revision contains unsupported links.'),
  badRevision:t('Commit nelze načíst. Aktualizuj seznam.','Could not read the commit. Refresh the list.'),
  partial:t('V místním Gitu chybí soubory tohoto commitu.','Some files for this commit are missing from local Git.'),
  fetchFailed:t('Stažení se nezdařilo. Zkontroluj připojení a přístup ke zdroji v Gitu.','Download failed. Check your connection and Git access.'),
  httpFailed:t('Úvodní stránka neodpověděla správně. Ověř její cestu a výpis serveru.','The start page did not respond correctly. Check the path and server log.'),
  retryOffer:t('Znovu vyber commit a ověř zdroj.','Select the commit again to check the source.'),
  generate:t('Příprava obrázků nebo dat selhala. Zkontroluj výpis.','Media or data preparation failed. Check the log.'),
  pauseFailed:t('Server se nepodařilo pozastavit.','Could not pause the server.'),
  serverFailed:t('Server skončil. Zkontroluj výpis a místní závislosti.','Server exited. Check the log and installed dependencies.')
})[e]||String(e||'')
function toast(msg){
 const el=$('#toast');el.textContent=msg;el.classList.add('show')
 clearTimeout(toastTimer);toastTimer=setTimeout(()=>el.classList.remove('show'),3800)
}
function requestHistory(id){
 if(!id||waiting.has(id))return
 waiting.add(id);send('history',{id})
}
function stamp(c,includeTime=false){
 const date=new Date(Number(c.time)*1000)
 if(isNaN(date))return ''
 return new Intl.DateTimeFormat(t('cs-CZ','en-GB'),{day:'numeric',month:'short',year:'numeric',...(includeTime?{hour:'2-digit',minute:'2-digit'}:{})}).format(date)
}
function status(id){
 let s=state(id).status
 return `<span class="pill ${s}"><i></i>${esc(words()[s])}</span>`
}
function controls(id,full=false){
 let s=state(id).status
 const play=s==='paused'?t('Pokračovat','Resume'):t('Spustit','Start')
 const pause=t('Pozastavit','Pause')
 return `<div class="controls" data-id="${id}">${s==='running'?btn('pause','pause',pause,full?pause:'','class="sub"'):btn('run','play',play,full?play:'',`class="primary" ${loading(id)?'disabled':''}`)}${btn('stop','stop',t('Zastavit','Stop'),'',`class="stop" ${active(id)?'':'disabled'}`)}</div>`
}
function header(){
 return `<header><b class="brand"><svg viewBox="0 0 40 40"><defs><linearGradient id="lg" x2=".3" y2="1"><stop stop-color="#48d4ff"/><stop offset="1" stop-color="#1564ff"/></linearGradient></defs><rect x="1" y="1" width="38" height="38" rx="10" stroke="#92e5ff" fill="url(#lg)"/><rect x="7" y="8" width="26" height="22" rx="3" fill="white"/><path stroke="#267bf7" stroke-width="2.1" d="M10 11h2m1 0h2m1 0h2"/><path fill="#1168e0" d="M17 15v12l10-6z"/><path stroke="white" d="M10 34h20"/></svg>WebDeck</b><div class="grow"></div>${btn('library','folders',t('Projekty','Projects'),t('Projekty','Projects'),'class="tab"')}${btn('settings','settings',t('Nastavení','Settings'),t('Nastavení','Settings'))}</header>`
}
function artwork(id){
 const tone=['#1b67de','#047889','#5545bd','#1763ad'][config.projects.findIndex(p=>p.id===id)%4]
 return `<svg class="art" viewBox="0 0 460 116" preserveAspectRatio="xMidYMid slice" style="background:${tone}">
 <defs><linearGradient id="a${id}" x2=".8" y2="1"><stop stop-color="#34caff" stop-opacity=".93"/><stop offset="1" stop-color="#0660e1" stop-opacity=".02"/></linearGradient>
 <linearGradient id="b${id}" x2="0" y2="1"><stop stop-color="#132ea0" stop-opacity=".2"/><stop offset="1" stop-color="#081e58" stop-opacity=".86"/></linearGradient></defs>
 <path fill="url(#a${id})" d="M0 0h460v116H0z"/><circle fill="#ccf8ff" opacity=".8" cx="339" cy="43" r="20"/>
 <path fill="#a5deff" opacity=".52" d="M0 85l57-44 37 29 42-46 60 41 75-42 55 42 39-12 41 29 54-44v78H0Z"/>
 <path fill="#c4f7ff" opacity=".64" d="M103 60l33-36 37 25-32-12 5 12-11-8zm128-14 40-23 27 21-30-10-10 9 1-8z"/>
 <path fill="#0064cc" opacity=".64" d="M0 49l68 34 65-19 48 22 89-31 50 25 64-43 76 41v38H0z"/>
 <path fill="url(#b${id})" d="M0 65l88 26 49-6 75 13 83-23 31 12 86-47 48 13v63H0z"/>
 <g fill="none" stroke="#fff" opacity=".65" stroke-width="1.5"><path d="M-5 98C95 64 211 115 289 67S405 44 465 8" stroke-dasharray="4 5"/><circle cx="289" cy="67" r="5" fill="#fff"/><circle cx="289" cy="67" r="11"/></g></svg>`
}
function card(p){
 const id=p.id,s=state(id),port=s.port||p.port, running=active(id)
 return `<article data-id="${id}" class="card"><button class="cover" data-a="open" aria-label="${esc(p.name)}">${artwork(id)}<span class="engine">${icon('code')}${esc(p.engine)}</span>${status(id)}</button>
 <div class="details"><div class="row"><button data-a="open" class="name">${esc(p.name)}</button>${btn('edit','more',t('Upravit projekt','Edit project'),'',running?'disabled':'')}</div>
 <div class="path" title="${esc(p.root)}">${esc(p.root)}</div>
 <div class="row bottom"><button class="text" data-a="history">${icon('git')}<span>${s.hash?s.hash.slice(0,7):':'+port}</span></button><div class="grow"></div>${controls(id,true)}</div></div></article>`
}
function library(){
 const list=config.projects.filter(p=>fold(p.name+' '+p.root).includes(fold(query)))
 const add=t('Přidat projekt','Add project')
 const n=config.projects.filter(p=>active(p.id)).length
 if(!list.some(p=>p.id===focusId))focusId=list[0]?.id||0
 app.innerHTML=header()+`<section class="library"><div class="row tools"><h1>${t('Moje projekty','My projects')}</h1><span class="number">${config.projects.length}</span><div class="grow"></div>
 ${config.projects.length>1?`<label class="search">${icon('search')}<input id="find" placeholder="${t('Hledat projekty','Find projects')}" value="${esc(query)}"></label>`:''}
 ${btn('add','add',add,add,'class="primary"')}</div>
 <div class="grid">${list.map(card).join('')}${!query?`<button class="new" data-a="add"><span>${icon('add')}</span><strong>${add}</strong><small>${t('Vyber složku s webem','Choose a website folder')}</small></button>`:''}</div>
 ${!list.length&&query?`<p>${t('Žádný odpovídající projekt.','No matching projects.')}</p>`:''}
 <section id="recent"></section></section>
 <footer><i class="led ${n?'on':''}"></i>${n?t('Aktivní projekty','Active projects')+' · '+n:t('Všechny servery jsou vypnuté','All servers stopped')}<div class="grow"></div>${n?btn('stopAll','stop',t('Zastavit vše','Stop all'),t('Zastavit vše','Stop all')):'WebDeck 1.5.0'}</footer>`
 recent()
}
function recent(){
 const block=$('#recent'),id=focusId,p=project(id)
 if(!block||!p)return
 const h=repo(id)
 if(!histories[id]&&!waiting.has(id))requestHistory(id)
 block.innerHTML=`<div class="row recentTitle">${icon('clock')}<h2>${t('Poslední commity','Recent commits')}</h2>
 ${config.projects.length>1?`<select id="focus">${config.projects.map(q=>`<option value="${q.id}" ${id===q.id?'selected':''}>${esc(q.name)}</option>`).join('')}</select>`:`<span>${esc(p.name)}</span>`}<div class="grow"></div>${btn('refresh','refresh',t('Načíst znovu','Refresh'))}
 ${btn('history','right',t('Časová osa','Timeline'),t('Časová osa','Timeline'),'class="text reverse"')}</div>
 <div class="list" data-id="${id}">${h.commits.slice(0,4).map(c=>`<button data-a="rev" data-hash="${c.hash}" title="${esc(c.msg)}"><code>${c.hash.slice(0,7)}</code><span>${esc(c.msg)}</span><time>${stamp(c,true)}</time></button>`).join('')||`<p>${esc(errorText(h.error)||t('Načítám historii…','Loading history…'))}</p>`}</div>`
}


function layout(){
 if(!selected||!attached)return
 const b=$('#viewport')?.getBoundingClientRect()
 const factor=window.devicePixelRatio
 if(!b||modal.open)send('rect',{x:0,y:0,right:0,bottom:0,full})
 else send('rect',{x:b.x*factor,y:b.y*factor,right:b.right*factor,bottom:b.bottom*factor,full,holes:overlayRegions(b,factor)})
}
const observer=new ResizeObserver(layout)
function begin(id,hash='',show=true){
 if(!project(id))return
 if(show){
    if(selected!==id) timeline=false
    selected=focusId=id
    if(!histories[id])requestHistory(id)
 }
 const prev=state(id)
 if(!['running','paused'].includes(prev.status)){
   states[id]={hash,status:'prepare',error:'',log:''}
 }else if(prev.hash!==hash){
   states[id]={...prev,pending:{hash,status:'prepare'},issue:null}
 }
 send('run',{id,hash})
 render()
}
function openProject(id,drawer=false){
 if(!project(id))return
 if(state(id).hash&&!repo(id).commits.some(c=>c.hash===state(id).hash))scope='all'
 timeline=drawer;filter='';selected=focusId=id
 if(!drawer&&!active(id))begin(id,'',true)
 else render()
 requestHistory(id)
}
function render(){
 closeDisplay(false)
 observer.disconnect()
 document.documentElement.lang=config.lang
 if(!current()){selected=0;library();return}
 const p=current(),id=p.id,s=state(id),h=repo(id)
 let running=s.status==='running',paused=s.status==='paused',failed=s.status==='failed'
 const port=s.port||p.port, path=locations[id]||p.path
 const name=s.hash?s.hash.slice(0,7):t('Pracovní verze','Working tree')
 const click=running?t('Pozastavit','Pause'):t('Spustit','Start')
 const size=wide?t('Celá šířka','Full width'):t('Telefon','Phone')
 const url='http://127.0.0.1:'+port+path
 app.innerHTML=`<div class="workspace"><nav class="row bar" data-id="${id}">
 ${btn('library','folders',t('Zpět na projekty','Back to projects'))}<strong title="${esc(p.name)}">${esc(p.name)}</strong><em></em>
 ${btn('back','left',t('Zpět','Back'),'',!running||!nav.back?'disabled':'')}
 ${btn('forward','right',t('Vpřed','Forward'),'',!running||!nav.forward?'disabled':'')}
 ${btn('reload','refresh',t('Obnovit','Reload'),'',running?'':'disabled')}${btn('home','home',t('Úvod','Home'),'',running?'':'disabled')}
 <div class="address">${icon('world')}<input id="url" aria-label="URL" value="${esc(url)}" ${running?'':'disabled'}>${btn('copy','link',t('Zkopírovat adresu','Copy address'))}</div>
 <div id="snapGroup">${compareButtons(id)}</div>
 ${btn('size',wide?'desktop':'mobile',size)}
 ${btn('fullscreen','fullscreen',t('Celá obrazovka (F11)','Full screen (F11)'),'',running?'':'disabled')}
 ${btn('devtools','code',t('Vývojářské nástroje','Developer tools'),'',running?'':'disabled')}
 ${btn('log','terminal',t('Výpis serveru','Server log'))}
 <button data-a="display" aria-expanded="false" aria-controls="viewPanel" title="${t('Zobrazení a přiblížení','View and zoom')}" aria-label="${t('Zobrazení a přiblížení','View and zoom')}" ${running?'':'disabled'}><span id="zoomReadout"></span>${icon('more')}</button>
 <em></em>${controls(id)}</nav>
 <div class="canvas ${wide?'mobile':''}">${running?`<div id="viewport"><span>${t('Načítám web…','Loading website…')}</span></div>`:`<section class="notice">
 <span class="bigicon ${loading(id)?'spin':''}">${icon(failed?'terminal':paused?'pause':loading(id)?'refresh':'world')}</span>
 <h2>${esc(failed?t('Náhled se nespustil','Preview unavailable'):words()[s.status])}</h2><p>${failed?esc(errorText(s.error)):esc(p.name)+' · '+esc(name)}</p>
 ${s.status==='off'&&timeline?`<p class="historyHint">${t('Přes ⓘ si prohlédneš změny bez spuštění webu. Kliknutím na kartu verzi spustíš.','Use ⓘ to inspect changes without starting the site. Select a card to run that version.')}</p>`:''}
 ${!loading(id)?btn('run','play',click,paused?t('Pokračovat','Resume'):t('Spustit','Start'),'class="primary"'):''}
 ${failed?downloadButton(s):''}
 ${failed&&s.log?btn('log','terminal',t('Výpis','Log'),t('Výpis','Log')):''}
 ${s.hash?btn('latest','git',t('Pracovní verze','Working tree'),t('Pracovní verze','Working tree')):''}
 </section>`}</div><section id="drawer" data-id="${id}"></section></div>`
 drawTimeline()
 const key=id+':'+port+':'+s.hash
 if(running){
   updateZoom()
   if(attached!==key){
     loadedUrl=''
     carriedUrl=path===p.path?'':new URL(url).href
     attached=key;send('visit',{id,path})
   }
   observer.observe($('#viewport'));layout()
 }else attached=''
}
function lineage(h,tip,first=false){
 const seen=new Set(),pending=[tip]
 while(pending.length){
   const key=pending.pop(),row=h.byHash.get(key)
   if(!row||seen.has(key))continue
   seen.add(key)
   pending.push(...(first?row.parents.slice(0,1):row.parents))
 }
 return h.all.filter(c=>seen.has(c.hash))
}
function indexHistory(h){
 // Git --date-order can disagree with the author dates printed on the cards.
 // Stable ties retain Git's child-before-parent order.
 h.all=h.commits.slice().sort((a,b)=>Number(b.time)-Number(a.time))
 h.refs=h.refs||[]
 h.byHash=new Map(h.all.map(c=>[c.hash,c]))
 for(const c of h.all){c.labels=[];c.parents=c.parents||[]}
 for(const ref of h.refs)h.byHash.get(ref.hash)?.labels.push(ref)
 h.commits=lineage(h,h.head)
 return h
}
function scopeOptions(h){
 const opt=(key,label)=>`<option value="${esc(key)}" ${scope===key?'selected':''}>${esc(label)}</option>`
 const groups=[['heads',t('Místní větve','Local branches')],['remotes',t('Vzdálené větve na disku','Remote-tracking branches')]]
 const list=[opt('head',h.branch||'HEAD'),opt('first',t('Hlavní linie','First parents')),opt('all',t('Všechny větve','All branches')),opt('merges',t('Sloučení','Merges')),opt('tags',t('Značky a milníky','Tags and milestones'))]
 list.splice(1,0,opt('favorites','★ '+t('Oblíbené','Favorites')+' · '+(h.all||[]).filter(c=>hasStar(selected,c.hash)).length))
 if(h.all?.some(c=>c.local!==undefined))list.splice(1,0,opt('local',t('Dostupné na disku','Available on disk')+' · '+h.all.filter(c=>c.local).length))
 for(const [kind,title] of groups){
   const names=(h.refs||[]).filter(r=>r.kind===kind&&(kind!=='heads'||r.name!==h.branch))
   if(names.length)list.push(`<optgroup label="${title}">${names.map(r=>opt(kind+'/'+r.name,r.name)).join('')}</optgroup>`)
 }
 return list.join('')
}
function visibleHistory(h){
 if(!h.all)return []
 let list
 switch(scope){
 case 'head':list=h.commits;break
 case 'favorites':list=h.all.filter(c=>hasStar(selected,c.hash));break
 case 'first':list=lineage(h,h.head,true);break
 case 'all':list=h.all;break
 case 'local':list=h.all.filter(c=>c.local);break
 case 'merges':list=h.all.filter(c=>c.parents.length>1);break
 case 'tags':list=h.all.filter(c=>c.labels.some(r=>r.kind==='tags'));break
 default:{
    const ref=h.refs.find(r=>r.kind+'/'+r.name===scope)
    if(ref)list=lineage(h,ref.hash)
    else{scope='head';list=h.commits}
 }}
 const terms=fold(filter).trim().split(/\s+/).filter(Boolean)
 if(!terms.length)return list
 return list.filter(c=>{
   c.search??=fold([c.msg,c.author,c.hash,...c.labels.map(r=>r.name),stamp(c)].join(' '))
   return terms.every(token=>c.search.includes(token))
 })
}
function mergeLinks(h,hash){
 const active=h.byHash?.get(hash),origin=h.byHash?.get(mergeFrom)
 const back=origin&&origin.parents.includes(hash)?btn('mergeBack','back',origin.msg,t('Zpět na sloučení','Back to merge')+' · '+mergeFrom.slice(0,7),'class="sub"'):''
 const parents=active?.parents||[]
 if(!back&&parents.length<2){
   const row=active||h.byHash?.get(h.head)
   if(!row)return ''
   const label=active?t('Změny v commitu','Commit changes'):t('Poslední commit','Latest commit')
   return `<div class="row parents">${btn('details','info',row.msg,label+' · '+row.hash.slice(0,7),`class="sub" data-hash="${row.hash}"`)}<span title="${esc(row.msg)}">${esc(row.msg)}</span></div>`
 }
 const links=parents.length<2?'':parents.map((key,i)=>{
   const p=h.byHash.get(key)
   const name=i===0?t('Před sloučením','Before merge'):t('Připojená větev','Merged branch')+(i>1?' '+i:'')
   return btn('parent','git',p?.msg||key,name+' · '+key.slice(0,7),`class="sub" data-hash="${key}" ${p?'':'disabled'}`)
 }).join('')
 return `<div class="row parents">${back}${links}</div>`
}
function downloadButton(problem){
 return problem?.offer?btn('download','down',t('Zkontrolovat stažení','Review download'),t('Doplnit z Gitu','Get from Git'),'class="primary"'):''
}
function confirmDownload(id,problem){
 const plan=problem?.offer
 if(!plan)return
 const short=plan.hash.slice(0,7)
 const where=plan.host==='file:///'?t('místní soubory','local files'):plan.host
 pop(t('Doplnit soubory z Gitu?','Retrieve missing Git files?'),
   `<div class="summary"><b>${esc(project(id).name)} · ${esc(short)}</b><p>${t('Zdroj','Source')} · ${esc(plan.remote)} (${esc(where)})</p>
   <p>${t('Chybějící objekty','Missing objects')} · ${plan.count}</p></div>
   <p>${t('WebDeck si vyžádá jen chybějící objekty této verze. Celková velikost není předem známá. Data zůstanou v místní databázi Gitu i po zastavení náhledu.','WebDeck requests only missing objects for this revision. The transfer size is unknown. The data stays in your local Git database after previewing.')}</p>
   <p>${t('Pracovní soubory ani větev se nezmění.','Your working files and branch stay unchanged.')}</p>`,
   cancel()+btn('retrieve','down',t('Stáhnout a otevřít','Download and open'),t('Stáhnout a otevřít','Download and open'),`class="primary" data-id="${id}" data-hash="${esc(plan.hash)}"`))
}
function changeBar(s){
 const item=s.pending||s.issue
 if(!item)return ''
 const name=item.hash?item.hash.slice(0,7):t('Pracovní verze','Working tree')
 const message=s.pending?words()[item.status]:errorText(item.error)
 const cancelLabel=s.pending?t('Zrušit přepnutí','Cancel switch'):t('Zavřít upozornění','Dismiss')
 return `<div class="row switchBar ${s.issue?'failed':''}" role="status">
 <strong>${esc(name)}</strong><span>${esc(message)}</span><div class="grow"></div>
 ${downloadButton(s.issue)}
 ${s.issue?.log?btn('issueLog','terminal',t('Výpis chyby','Error log')):''}
 ${btn('cancelSwitch','close',cancelLabel,s.pending?cancelLabel:'')}</div>`
}
function drawTimeline(){
 const area=$('#drawer');if(!area)return
 const id=selected,s=state(id),h=repo(id),visible=visibleHistory(h)
 const name=s.hash?s.hash.slice(0,7):t('Pracovní verze','Working tree')
 const toggle=t('Časová osa','Timeline')
 const labels=h.byHash?.get(s.hash)?.labels.map(r=>r.name).join(' · ')
 const caption=s.hash?(labels||t('Náhled','Preview')):(h.branch||'Git')
 area.innerHTML=`${changeBar(s)}<div class="row strip">${status(id)}<div class="repo">${icon('git')}<span title="${esc(caption)}">${esc(caption)}</span><b>${name}</b></div>
 ${s.hash?btn('latest','back',t('Návrat k pracovní verzi','Return to working tree'),t('Pracovní verze','Working tree'),'class="sub"'):''}
 <div class="grow"></div>
 <button class="toggle" data-a="toggle" aria-expanded="${timeline}">${icon('clock')}${toggle} <span id="matches">${visible.length}</span>${icon(timeline?'down':'up')}</button></div>
 ${s.warning?`<div class="warn">${t('Závislosti se od tohoto commitu změnily. Náhled používá aktuálně nainstalované balíčky.','Dependencies have changed. This preview uses the installed packages.')}</div>`:''}
 ${timeline?`<div class="row historyHead">
 <select id="scope" aria-label="${t('Větve a milníky','Branches and milestones')}">${scopeOptions(h)}</select>
 <label class="search">${icon('search')}<input id="filter" placeholder="${t('Zpráva, autor, značka…','Message, author, tag…')}" value="${esc(filter)}"></label>
 ${btn('refresh','refresh',t('Aktualizovat historii','Refresh history'))}
 <small>${esc(h.error?errorText(h.error):waiting.has(id)?t('Načítám…','Loading…'):t('Náhled nepřepne větev v Gitu','Preview leaves your branch in place'))}</small>
 <div class="grow"></div>${btn('newer','left',t('Novější commit','Newer commit'),t('Novější','Newer'))}${btn('older','right',t('Starší commit','Older commit'),t('Starší','Older'),'class="reverse"')}</div>
 ${mergeLinks(h,s.hash)}
 <div class="track" data-id="${id}"></div>`:''}`
 if(timeline)cards(true,visible)
 requestAnimationFrame(layout)
}
function cards(center,list=visibleHistory(repo(selected))){
 const track=$('.track');if(!track)return
 const h=repo(selected),hash=state(selected).hash
 const i=list.findIndex(c=>c.hash===hash)
 $('#matches').textContent=list.length
 $('[data-a="newer"]').disabled=i<0||(i===0&&!!filter.trim())
 $('[data-a="older"]').disabled=i+1>=list.length
 const work=filter.trim()?'':`<button class="tile live ${hash?'':'selected'}" data-a="latest"><span>${icon('git')}${esc(h.branch||'Git')}</span><b>${t('Pracovní verze','Working tree')}</b><small>${h.dirty?t('Změněné soubory','Changed files')+' · '+h.dirty:t('Aktuální soubory','Current files')}</small></button>`
 track.innerHTML=work+list.map(c=>{
    const merge=c.parents.length>1
    const names=c.labels.map(r=>(r.kind==='tags'?'◆ ':'')+r.name)
    const label=[c.local===false?t('Chybí soubory','Missing files'):'',merge?t('Sloučení','Merge'):'',...names].filter(Boolean).join(' · ')
    const detail=[label,c.msg,c.author,stamp(c,true)].filter(Boolean).join(' · ')
    const files=t('Podrobnosti a změněné soubory','Details and changed files')
    return `<article class="version">
    <button class="tile ${c.hash===hash?'selected':''}" data-a="rev" data-hash="${c.hash}" title="${esc(detail)}"><span><code>${c.hash.slice(0,7)}</code>${stamp(c)}</span><b>${esc(c.msg)}</b><small class="${label?'ref':''}">${esc(label||c.author)}</small></button>
    ${starButton(selected,c.hash)}${btn('details','info',files,'',`class="inspect" data-hash="${c.hash}"`)}
    </article>`
 }).join('')+(!list.length&&!h.error&&!waiting.has(selected)?`<p>${scope==='favorites'&&!filter?t('Označ commit hvězdičkou.','Star a commit to save it here.'):t('Nic nenalezeno','No matches')}</p>`:'')
 if(center)track.querySelector('.selected')?.scrollIntoView({block:'nearest',inline:'center'})
 else track.scrollLeft=0
}
function pop(title,body,foot=''){
 closeDisplay(false)
 $('#toast').classList.remove('show')
 modal.innerHTML=`<div class="row poptitle"><h2>${esc(title)}</h2><div class="grow"></div>${btn('cancel','close',t('Zavřít','Close'))}</div>${body}${foot?`<div class="row popfoot">${foot}</div>`:''}`
 modal.showModal();layout()
}
function input(label,key,val,browse=false,type='text'){
 return `<label class="field">${esc(label)}<span><input id="${key}" type="${type}" value="${esc(val)}" spellcheck="false">${browse?btn('choose','folders',t('Vybrat','Choose'),'',`data-field="${key}"`):''}</span></label>`
}
const cancel=()=>btn('cancel','',t('Zrušit','Cancel'),t('Zrušit','Cancel'))
const save=(kind)=>btn(kind,'',t('Uložit','Save'),t('Uložit','Save'),'class="primary"')
function editor(id){
 const p=project(id)||{name:'',root:'',port:8080,path:'/'}
 if(!id)while(config.projects.some(q=>q.port===p.port))p.port++
 pop(id?t('Upravit projekt','Edit project'):t('Přidat projekt','Add project'),
 `<div id="editor" data-id="${id}">${input(t('Složka webu','Site folder'),'root',p.root,true)}
 ${input(t('Název projektu','Project name'),'name',p.name)}
 <div class="pair">${input('Port','port',p.port,false,'number')}${input(t('Výchozí cesta','Start path'),'path',p.path)}</div>
 <p>${t('Vyber kořen projektu Vite s nainstalovanými závislostmi nebo složku s HTML. Spouštěj jen důvěryhodné projekty a commity. Vite spouští jejich kód na tomto počítači.','Choose a Vite root with installed dependencies or an HTML folder. Only open trusted projects and commits. Vite runs their code on this PC.')}</p></div>`,
 `${id?btn('remove','',t('Odebrat z knihovny','Remove from library'),t('Odebrat z knihovny','Remove from library'),'class="danger"'):''}<div class="grow"></div>${cancel()}${save('save')}`)
}
function settings(){
 pop(t('Nastavení','Settings'),`<label class="field">${t('Jazyk','Language')}<select id="lang"><option value="cs">Čeština</option><option value="en" ${config.lang==='en'?'selected':''}>English</option></select></label>
 <label class="field">${t('Vzhled','Appearance')}<select id="theme">
 ${[['system',t('Podle systému','System')],['light',t('Světlý','Light')],['dark',t('Tmavě modrý','Dark blue')]].map(([key,title])=>`<option value="${key}" ${config.theme===key?'selected':''}>${title}</option>`).join('')}</select></label>
 ${input('Node.js · node.exe','node',config.node,true)}${input('Git · git.exe','git',config.git,true)}
 <p>${t('Prázdná cesta použije nástroje ze systému. Doporučený je Node.js 24. Po zavření WebDecku se zastaví všechny jeho servery a odstraní se dočasné revize.','Leave paths empty to use system tools. Node.js 24 is recommended. Closing WebDeck stops its servers and removes temporary revisions.')}</p>`,
 `WebDeck 1.5.0<div class="grow"></div>${cancel()}${save('prefs')}`)
}


function logBox(log){
 pop(t('Výpis serveru','Server log'),`<pre>${esc(log||t('Zatím bez zpráv.','No messages yet.'))}</pre>`)
 const pre=modal.querySelector('pre');pre.scrollTop=pre.scrollHeight
}
document.addEventListener('click',e=>{
 const b=e.target.closest('button[data-a]');if(!b||b.disabled)return
 const action=b.dataset.a,id=+(b.closest('[data-id]')?.dataset.id||selected||focusId),p=project(id),s=state(id)
 switch(action){
 case 'display':showDisplay(true);break
 case 'fullscreen':case 'zoomIn':case 'zoomOut':case 'zoomReset':displayAction(action);break
 case 'library':scope='head';mergeFrom='';selected=0;nav={};send('hide');attached='';filter='';timeline=false;query='';render();requestHistory(focusId);break
 case 'add':editor(0);break
 case 'star':send('favorite',{id,hash:b.dataset.hash,enabled:!hasStar(id,b.dataset.hash)});break
 case 'details':openDetails(id,b.dataset.hash);break
 case 'openDetailsVersion':modal.close();mergeFrom='';begin(id,b.dataset.hash);break
 case 'copyHash':
   $('#objectId').select()
   if(document.execCommand('copy'))b.textContent=t('Zkopírováno','Copied')
   break
 case 'snap':takeShot(id);break
 case 'clearShot':clearShot();break
 case 'pair':case 'wipe':case 'discardA':case 'replaceA':break
 case 'edit':editor(id);break
 case 'cancel':modal.close();break
 case 'choose':send('choose',{field:b.dataset.field});break
 case 'settings':settings();break
 case 'prefs':send('prefs',{node:$('#node').value.trim(),git:$('#git').value.trim(),lang:$('#lang').value,theme:$('#theme').value});break
 case 'save':{
   const port=Number($('#port').value)
   if(!Number.isInteger(port)||port<1024||port>65535)return receive({type:'error',error:'invalid'})
   send('save',{project:{id:+$('#editor').dataset.id,name:$('#name').value.trim(),root:$('#root').value.trim(),port,path:$('#path').value.trim()||'/'}})
   break
 }
 case 'remove':{
  const k=+$('#editor').dataset.id
  pop(t('Odebrat projekt?','Remove project?'),`<p>${esc(project(k).name)} · ${t('Soubory a historie Git zůstanou na disku.','Files and Git history will stay on disk.')}</p>`,cancel()+btn('confirmRemove','',t('Odebrat','Remove'),t('Odebrat','Remove'),`class="danger" data-id="${k}"`));break
 }
 case 'confirmRemove':send('remove',{id});break
 case 'history':openProject(id,true);break
 case 'open':openProject(id);break
 case 'run':begin(id,s.hash||'',true);break
 case 'issueLog':logBox(s.issue?.log);break
 case 'download':confirmDownload(id,s.issue||s);break
 case 'retrieve':{
    const plan=(s.issue||s).offer
    modal.close()
    if(plan&&plan.hash===b.dataset.hash)send('retrieve',{id,hash:plan.hash})
    else toast(errorText('retryOffer'))
    break
 }
 case 'cancelSwitch':case 'pause':case 'stop':case 'stopAll':send(action,{id});break
 case 'rev':mergeFrom='';begin(id,b.dataset.hash);timeline=true;drawTimeline();break
 case 'parent':{
    mergeFrom=s.hash;filter=''
    if(!visibleHistory(repo(id)).some(c=>c.hash===b.dataset.hash))scope='all'
    begin(id,b.dataset.hash);break
 }
 case 'mergeBack':{
    const hash=mergeFrom;mergeFrom='';filter=''
    if(!visibleHistory(repo(id)).some(c=>c.hash===hash))scope='all'
    if(hash)begin(id,hash);break
 }
 case 'latest':filter='';mergeFrom='';scope='head';begin(id,'');break
 case 'older':case 'newer':{
  let h=visibleHistory(repo(id)),n=h.findIndex(c=>c.hash===s.hash)+(action==='older'?1:-1)
  if(n>=-1&&(n===-1||h[n])){mergeFrom='';begin(id,h[n]?.hash||'')}
  break
 }
 case 'refresh':requestHistory(id);break
 case 'toggle':timeline=!timeline;filter='';if(timeline)requestHistory(id);if(s.status==='off')render();else drawTimeline();break
 case 'log':if(!active(id))logBox(s.log);else send('log',{id});break
 case 'size':wide=!wide;render();break
 case 'home':{
    const target=new URL(p.path,'http://127.0.0.1:'+s.port)
    layout()
    if(!target.hash&&nav.url===target.href&&loadedUrl===target.href)send('scrollTop',{id})
    else send('visit',{id,path:p.path})
    break
 }
 case 'copy':$('#url').select();if(document.execCommand('copy'))toast(t('Adresa zkopírována','Address copied'));break
 default:send(action,{id})
 }
})
modal.addEventListener('close',layout)
document.addEventListener('input',e=>{
 if(e.target.id==='filter'){filter=e.target.value;cards(false)}
 if(e.target.id==='find'){
   query=e.target.value;const pos=e.target.selectionStart;library();$('#find').focus();$('#find').setSelectionRange(pos,pos)
 }
})
document.addEventListener('change',e=>{
 if(e.target.id==='baseCommit'){loadChanges();return}
 if(e.target.id==='scope'){scope=e.target.value;filter='';drawTimeline()}
 if(e.target.id==='focus'){focusId=+e.target.value;recent()}
})
document.addEventListener('wheel',e=>{
 const track=e.target.closest('.track')
 if(track&&Math.abs(e.deltaY)>Math.abs(e.deltaX)){e.preventDefault();track.scrollLeft+=e.deltaY}
},{passive:false})
document.addEventListener('keydown',e=>{
 if(e.key==='Escape'&&!viewPanel.hidden){e.preventDefault();closeDisplay();return}
 if(e.key==='Enter'&&e.target.id==='url'){
    let path=e.target.value.trim(),prefix='http://127.0.0.1:'+state(selected).port
    if(path.startsWith(prefix+'/'))path=path.slice(prefix.length)
    if(!path.startsWith('/')||path.startsWith('//'))return toast(errorText('localOnly'))
    send('visit',{id:selected,path})
 }
 if(modal.open||!selected)return
 if(e.key==='Escape'&&timeline)$('[data-a="toggle"]').click()
 if(state(selected).status!=='running')return
 if(e.key==='F5'){e.preventDefault();send('reload')}
 if(e.key==='F12'){e.preventDefault();send('devtools')}
})
function receive(m){
 switch(m.type){
 case 'shortcut':displayAction(m.command);break
 case 'siteFocus':if(menuPinned)closeDisplay();break
 case 'fullscreen':applyFullscreen(m.enabled);break
 case 'zoom':
    if(selected&&attached){
       const changed=zoom!==m.percent
       zoom=m.percent;updateZoom()
       if(m.changed&&changed&&!modal.open&&!menuPinned)showDisplay(false)
    }
    break
 case 'appearance':document.documentElement.dataset.theme=m.dark?'dark':'light';break
 case 'config':config=m;render();break
 case 'favorites':updateStars(m);break
 case 'changes':showChanges(m);break
 case 'snapshot':void receiveShot(m);break
 case 'history':
    waiting.delete(m.id);histories[m.id]=indexHistory(m)
    if(selected===m.id)drawTimeline();else if(!selected&&focusId===m.id)recent()
    break
 case 'state':{
    const prior=state(m.id)
    if(m.id===selected&&(prior.hash!==m.hash||prior.port!==m.port||m.status!=='running'))nav={}
    if((m.pending?.status||m.status)==='fetch')refreshAfter.add(m.id)
    const resolved=prior.issue?.offer||prior.offer
    if(resolved)refreshAfter.add(m.id)
    if(!m.pending&&['running','failed','off'].includes(m.status)&&refreshAfter.delete(m.id))requestHistory(m.id)
    states[m.id]=m
    if(['off','failed'].includes(m.status)&&(reference?.id===m.id||shot?.id===m.id))clearShot()
    if(m.id===selected&&m.status!=='running')attached=''
    if(!selected||m.id===selected)render()
    break
 }
 case 'chosen':{
    const field=modal.querySelector('#'+m.field);if(!field)break
    field.value=m.path
    if(m.field==='root'&&!$('#name').value)$('#name').value=m.path.split(/[\\/]/).pop()
    break
 }
 case 'saved':
    modal.close();for(const id in histories)delete histories[id]
    if(m.id){focusId=m.id;delete locations[m.id];delete states[m.id]}
    query='';render();break
 case 'loaded':
    if(attached&&m.url.startsWith('http://127.0.0.1:'+state(selected).port+'/')){
       loadedUrl=m.success&&m.http<400?m.url:''
       send('zoom',{id:selected})
       layout()
    }
    if(carriedUrl&&selected&&attached&&m.url===carriedUrl){
       carriedUrl=''
       if(m.http===404||m.http===410){
          const path=current().path
          locations[selected]=path
          send('visit',{id:selected,path})
          toast(t('V této verzi stránka chybí. Otevírám úvod projektu.','This page is missing in this version. Opening the start page.'))
       }
    }
    break
 case 'address':
    if(!selected||!attached)break
    {const origin='http://127.0.0.1:'+state(selected).port
    if(!m.url.startsWith(origin+'/'))break
    locations[selected]=m.url.slice(origin.length);nav=m
    if($('#url')&&document.activeElement!==$('#url'))$('#url').value=m.url
    for(const dir of ['back','forward']){
     const el=$('[data-a='+dir+']');if(el)el.disabled=!m[dir]
    }}
    break
 case 'log':logBox(m.log);break
 case 'error':
   if(modal.open){
     let warn=modal.querySelector('.issue')
     if(!warn){warn=document.createElement('p');warn.className='issue';modal.append(warn)}
     warn.textContent=errorText(m.error)
   }else toast(errorText(m.error))
   break
 }
}
window.addEventListener('resize',layout)
window.addEventListener('focus',layout)
window.chrome.webview.addEventListener('message',e=>receive(e.data))
