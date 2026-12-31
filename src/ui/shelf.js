const shelf=(()=>{
const paths={
 home:'M3 10 12 3 21 10V21H15V14H9V21H3Z',grid:'M3 3h7v7H3z M14 3h7v7h-7z M3 14h7v7H3z M14 14h7v7h-7z',
 layer:'M2 7 12 2 22 7 12 12Z M2 12 12 17 22 12 M2 17 12 22 22 17',menu:'M3 5h18 M3 12h18 M3 19h18',
 gear:'M10 2h4l.6 3.2 2 .8 2.7-1.6 2.2 3.4-2.1 2.2v4l2.1 2.2-2.2 3.4-2.7-1.6-2 .8L14 22h-4l-.6-3.2-2-.8-2.7 1.6-2.2-3.4L4.6 14v-4L2.5 7.8l2.2-3.4L7.4 6l2-.8Z M15.5 12a3.5 3.5 0 1 1-7 0 3.5 3.5 0 1 1 7 0',
 help:'M22 12A10 10 0 1 1 2 12a10 10 0 1 1 20 0 M9 9a3 3 0 1 1 4.4 2.7Q12 12.5 12 14 M12 17h.1',
 search:'M18 10.5a7.5 7.5 0 1 1-15 0 7.5 7.5 0 1 1 15 0 M16 16l5 5',close:'M5 5l14 14M19 5 5 19',plus:'M4 12h16 M12 4v16',minus:'M4 12h16',right:'M9 5l7 7-7 7',back:'M15 5l-7 7 7 7',expand:'M3 9V3h6 M15 3h6v6M21 15v6h-6 M9 21H3v-6',
 play:'M6 3 21 12 6 21Z',pause:'M7 5v14 M17 5v14',stop:'M5 5h14v14H5Z',dots:'M5 12h.2M12 12h.2M19 12h.2', history:'M3 10a9 9 0 1 1 1 7 M3 4v6h6 M12 7v5l4 2',web:'M2 4h20v16H2Z M2 9h20M6 6.5h.2 M9 6.5h.2',branch:'M5 3v12 M8 18a3 3 0 1 1-6 0 3 3 0 1 1 6 0 M8 17q10 0 10-9 M21 5a3 3 0 1 1-6 0 3 3 0 1 1 6 0',compare:'M3 4h18v16H3zM12 2v20M6 12h3M15 12h3',monitor:'M2 4h20v13H2Z M12 17v4 M7 21h10',check:'M4 12l5 5 11-11',open:'M11 5H4v15h15v-7 M12 12l9-9 M14 3h7v7',code:'M7 7 2 12 7 17 M17 7l5 5-5 5 M14 4l-4 16',refresh:'M20 9a8.6 8.6 0 1 0 0 7 M20 3v6h-6',cube:'M12 2 22 7v10l-10 5-10-5V7Z M2 7l10 5 10-5 M12 12v10 M7 4.5l10 5',guide:'M2 4q6-2 10 2 4-4 10-2v15q-6-2-10 2-4-4-10-2Z M12 6v15',tool:'M14 4a6 6 0 0 0-3 7l-8 8a2 2 0 0 0 3 3l8-8a6 6 0 0 0 7-8l-4 4-3-1-1-3 4-4Z',spool:'M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0 M15 12a3 3 0 1 1-6 0 3 3 0 1 1 6 0 M6 12q0-5 6-6 M18 12q0 5-6 6',plug:'M6 8h12v4a6 6 0 0 1-12 0Z M9 3v5 M15 3v5 M12 18v4 M4 8h16',nozzle:'M6 3h12v5H6z M5 10h14v5l-5 4h-4l-5-4Z M12 19v3',info:'M22 12A10 10 0 1 1 2 12a10 10 0 1 1 20 0 M12 11v6 M12 7v.3',moon:'M20 15a9.5 9.5 0 0 1-11-12A9.6 9.6 0 1 0 20 15',sun:'M17 12a5 5 0 1 1-10 0 5 5 0 1 1 10 0 M12 1v2 M12 21v2 M1 12h2 M21 12h2 M4 4l2 2M18 18l2 2M4 20l2-2M18 6l2-2',printer:'M6 9V3h12v6M6 17H2V9h20v8h-4 M6 14h12v7H6Z M18 11h1',folder:'M2 5h8l2 3h10v12H2Z M2 11h20'
}
const I=(k,z=18)=>k?`<svg aria-hidden="true" width="${z}" height="${z}" viewBox="0 0 24 24" fill="${['stop','play'].includes(k)?'currentColor':'none'}" stroke="currentColor" stroke-width="${['dots','pause'].includes(k)?3.4:1.75}" stroke-linecap="round" stroke-linejoin="round"><path d="${paths[k]}"/></svg>`:''
let serial=0;
function logo(o,z=40){
const id='logo'+serial++
return `<svg width="${z}" height="${z}" viewBox="0 0 96 96" aria-hidden="true"><defs><linearGradient id="${id}" x2=".28" y2="1"><stop stop-color="${o?'#ffe2ee':'#ffe6b4'}"/><stop offset="1" stop-color="${o?'#ff8fb7':'#ff9b67'}"/></linearGradient></defs>
<rect x="2" y="2" width="92" height="92" rx="23" fill="url(#${id})"/><path d="M12 28Q13 11 31 10H61" fill="none" stroke="#fff" opacity=".53" stroke-width="3" stroke-linecap="round"/>
${o?`<path fill="#252036" d="M10 66q10-11 20-10 5-12 17-21-2-8-12-14 17-1 25 8 15-6 21 0 11 13-27 26 6 8 16 6-15 13-25-2-9 1-13 6 0 10-14 15l4-12Z"/><path fill="#fff9fc" d="M27 67Q46 48 52 48 63 49 83 36 79 48 53 55L45 59Q39 59 27 67M57 39q6-10 14-7-2 7-14 7"/><path d="M46 51q1 14 22 10-21 16-28-6Z" fill="#252036"/><circle cx="74" cy="36" r="1.7" fill="#fff"/><path d="M35 74Q44 67 55 73T83 69 M43 81Q49 78 57 81" fill="none" stroke="#883654" stroke-width="3.7" stroke-linecap="round"/>`:`<g stroke="#362334" stroke-width="4" stroke-linejoin="round"><rect x="15" y="21" width="60" height="49" rx="8" fill="#fff6e3"/><path d="M16 33H74"/><path d="M26 50 84 26 64 79 50 62 37 73 38 55Z" fill="#dc5b33"/><path d="M26 50 84 26 42 57 37 73 38 55Z" fill="#fff9ec"/><path d="M84 26 47 58 64 79Z" fill="#ffad6e"/></g><circle cx="24" cy="27.5" r="2" fill="#362334"/><circle cx="31" cy="27.5" r="2" fill="#362334"/>`}
<path fill="white" d="M${o?'23 28':'78 8'}l2.6 7 7 2.6-7 2.4-2.6 7-2.5-7-7-2.4 7-2.6Z"/></svg>`}
function art(w,h,body,align='xMidYMid slice'){return `<svg class="art" viewBox="0 0 ${w} ${h}" preserveAspectRatio="${align}" aria-hidden="true">${body}</svg>`}
const times=(n,f)=>Array.from({length:n},(_,i)=>f(i)).join('')
function landscape(style,rev=0){
 const id='land'+serial++,pal=[['#ee956e','#ffdb95','#d57d66','#964e54','#4e344d','#231e36'],['#182555','#5089be','#668fd2','#36619a','#203d7b','#112348'],['#98c9bc','#f9e5b4','#91afa3','#5a928c','#286363','#0a4146']][style%3]
 let s=`<defs><linearGradient id="${id}" x2=".08" y2="1"><stop stop-color="${pal[0]}"/><stop offset=".76" stop-color="${pal[1]}"/></linearGradient></defs><rect width="720" height="250" fill="url(#${id})"/>`
 if(style%3===1){
 s+=times(80,i=>`<circle cx="${(i*637)%720}" cy="${(i*i*31)%176}" r="${.6+i%3*.38}" fill="#b9f1ff" opacity=".65"/>`)
 s+=times(32,i=>`<path d="M-50 ${52+i*3} Q120 ${210+i*2} 282 ${125+i*2} T550 ${94+i} T810 ${56+i*4}" fill="none" stroke="#63e2fe" opacity=".34" stroke-width="1.2"/>`)
 s+=`<path d="M0 180Q90 154 180 157H279Q321 158 346 118T413 79H716 M185 157Q246 158 290 186T378 213Q460 220 504 139T627 79" fill="none" stroke="#a9fbf4" stroke-width="5"/><path d="M0 192 172 146 253 172 367 198 511 132 610 170 720 125V250H0Z" fill="#0b204e" opacity=".28"/>`+[[140,157],[331,139],[446,79],[486,168],[609,79]].map(([x,y])=>`<circle cx="${x}" cy="${y}" r="22" fill="#93fbfa" opacity=".2"/><circle cx="${x}" cy="${y}" r="11" fill="#122b57" stroke="#aff9f2" stroke-width="4"/>`).join('')
 }else{
 const sun=style%3?448:417
 s+=`<circle cx="${sun}" cy="111" r="67" fill="#fff4bf" opacity=".27"/><circle cx="${sun}" cy="111" r="51" fill="#fff5c9"/>`+times(17,i=>`<path d="M${i*191%700} ${20+i*71%118}h${i*53%117}" stroke="#fff5d4" opacity=".48" stroke-width="${1+i%4}" stroke-linecap="round"/>`)
 ;['M0 135 61 95 92 116 127 89 218 144 267 128 334 157 437 128 482 137 615 85 704 146 720 139','M0 114 73 144 114 125 185 159 264 174 351 158 412 172 542 143 588 113 620 120 670 101 720 116','M0 137 97 164 160 185 213 180 273 205 316 200 410 167 479 185 568 155 638 176 720 154','M0 196 80 192 162 212 261 238 340 234 436 217 529 223 636 190 720 173'].forEach((p,i)=>s+=`<path d="${p} V260H0Z" fill="${pal[i+2]}"/>`)
 if(style%3===0){
 s+=`<g transform="translate(270,110) rotate(-8)" fill="#2b2234" stroke="#2b2234" stroke-linecap="round"><path d="M-150-10 48-5Q91-4 113 23Q126 41 83 43H21Q-5 41-18 17L-142-1Z"/><path d="M-136 2l-15-41h10l23 32ZM-133-3l11 22h6l-4-22M14 0l6-14h44L77 0"/><path stroke-width="6" d="M38-13V-32"/><path stroke-width="4" d="M-120-34H198M-148-25l21 32M-153 3l30-25M30 43l-7 11M82 42l8 13M4 55H99q9 0 14-5"/><path fill="#fcb481" d="M70 1Q94 4 106 21H76ZM53 1h11l6 20H51ZM29 1h17l-2 19H22Z"/></g>`
 }else{
 s+=`<path d="M108 155 209 80 267 131 324 91 412 161Z" fill="#f4e3bf" opacity=".7"/><path d="M139 151 209 80 196 112 209 105 232 129 222 108 272 146 324 91 318 109 349 130 391 163Z" fill="#5c8c88"/>`
 s+=times(96,i=>{let x=i*8,y=197+Math.sin(x*.021)*14,h=(14+(i*29%37))*(.5+Math.abs(x-340)/450);return `<path transform="translate(${x} ${y}) scale(${h/31})" d="M0-31 6-15 3-16 9-5 6-5 13 8 0 14-12 8-7-5-10-5-4-17-6-16Z" fill="${pal[4]}"/>`})
 s+=`<path d="M0 206H720V250H0" fill="#103f46"/><path d="M288 207h301l-72 7H393l30 7-150 2 103-8Z" fill="#ecdcac" opacity=".76"/>`
 }}
 if(rev)s+=`<rect width="720" height="250" fill="#192b70" opacity="${.2+rev*.07}"/>`
 return art(720,250,s)
}
const B=(a,l,k='',c='')=>`<button data-a="${a}" class="btn ${c}">${I(k,17)}${l}</button>`
const T=(a,l,k,c='')=>`<button data-a="${a}" class="tool ${c}" title="${l}" aria-label="${l}">${I(k,19)}</button>`
const L=(a,l,k='right')=>`<button data-a="${a}" class="link">${l}${I(k,15)}</button>`
const sw=(a,l,v)=>`<button role="switch" aria-label="${l}" aria-checked="${v}" data-a="${a}" class="sw"></button>`
const heading=(h,p='',actions='')=>`<div class="title"><div><h1>${h}</h1>${p?`<p>${p}</p>`:''}</div><div class="controls">${actions}</div></div>`
const pill=(s,k='running')=>`<span class="state ${k}"><i class="dot"></i>${s}</span>`

let expanded=false, group=0
function card(p) {
 const id=p.id,s=state(id),port=s.port||p.port, running=active(id)
 const edit=T('edit',t('Upravit projekt','Edit project'),'dots').replace('<button',running?'<button disabled':'<button')
 const actions=running?B('open',t('Otevřít','Open'),'open','soft')+
   (loading(id)?'':s.status==='paused'?T('run',t('Pokračovat','Resume'),'play'):T('pause',t('Pozastavit','Pause'),'pause'))+
   T('stop',t('Zastavit','Stop'),'stop'):B('run',t('Spustit','Start'),'play','main')+B('history',t('Historie','History'),'history','adj')
 const branch=s.hash?s.hash.slice(0,7):repo(id).branch||t('Historie','History')
 return `<article class="card" data-id="${id}"><button class="cover" data-a="open" aria-label="${esc(p.name)}">${landscape((id-1)%3)}<span class="stacktag flex">${I('code',14)}${esc(p.engine)}</span></button>
 <div class="meta"><div class="split"><h2 class="grow"><button data-a="open" title="${esc(p.name)}">${esc(p.name)}</button></h2>${pill(esc(words()[s.status]),running?s.status==='paused'?'paused':'running':'stopped')}${edit}</div>
 <div class="info flex"><button data-a="history">${I('branch',15)}<span class="clip">${esc(branch)}</span></button>·<span>localhost:${port}</span></div>
 <div class="path clip" title="${esc(p.root)}">${esc(p.root)}</div>
 <div class="controls">${actions}</div></div></article>`
}
function show() {
 const old=$('.shelfBody')?.scrollTop||0
 const projects=config.projects,n=projects.filter(p=>active(p.id)).length
 const list=projects.filter(p=>fold(p.name+' '+p.root).includes(fold(query))&&
   (!group||group===(state(p.id).status==='paused'?2:active(p.id)?1:3)))
 if(!list.some(p=>p.id===focusId))focusId=list[0]?.id||0
 const pages=[['browse','grid',t('Projekty','Projects')],['previewSite','web',t('Náhled webu','Site preview')],
 ['timelineSite','history',t('Časová osa','Timeline')],['comparison','compare',t('Porovnání','Comparison')],
 ['settings','gear',t('Nastavení','Settings')],['support','help',t('Nápověda','Help')]]
 const labels=[t('Všechny','All'),t('Běžící','Running'),t('Pozastavené','Paused'),t('Zastavené','Stopped')]
 const placeholder=t('Hledat projekty','Find projects')
 app.innerHTML=`<div class="shelf"><div class="deckShell ${expanded?'open':''}">
 <div class="logo"><button data-a="browse">${logo(false,40)}<span class="word">WebDeck</span></button></div>
 <div class="bar"><span class="word">WebDeck</span><label class="cmd">${I('search')}<input class="grow" id="find" aria-label="${placeholder}" placeholder="${placeholder}" value="${esc(query)}"><kbd>Ctrl K</kbd></label><div class="flex health"><i class="dot" style="color:var(${n?'--good':'--dim'})"></i>${n?t('Aktivní projekty','Active projects')+' · '+n:t('Vše vypnuto','All stopped')}</div></div>
 <aside><button data-a="rail" title="${t('Navigace','Navigation')}">${I('menu')}</button>${pages.map(([a,k,label],i)=>`${i===4?'<div class="grow"></div>':i===2?'<hr>':''}<button data-a="${a}" title="${label}" aria-label="${label}" class="${i?'':'on'}">${I(k,21)}<span>${label}</span></button>`).join('')}</aside>
 <section class="shelfBody"><div class="stack">${heading(t('Moje projekty','My projects')+` <span class="count">${projects.length}</span>`,'',B('add',t('Přidat projekt','Add project'),'plus','main'))}
 <div class="split wrap"><div class="tools wrap">${labels.map((v,i)=>`<button data-a="group" data-group="${i}" class="chip ${i===group?'on':''}" aria-pressed="${i===group}">${v}</button>`).join('')}</div>${n?L('stopAll',t('Zastavit vše','Stop all'),'stop'):''}</div>
 <div class="projects ${list.length<3?'few':''}">${list.map(card).join('')||`<p>${projects.length?t('Žádná shoda','No matching projects'):t('Vyber složku s webem.','Choose a website folder.')}</p>`}</div>
 <section class="panel" id="recent" ${focusId?'':'hidden'}></section></div></section></div></div>`
 recent()
 $('.shelfBody').scrollTop=old
}
function action(a,b) {
 switch(a){
 case 'rail':expanded=!expanded;show();break
 case 'group':group=+b.dataset.group;show();break
 case 'browse':group=0;query='';show();break
 case 'previewSite':case 'timelineSite':
   if(!focusId){toast(t('Nejprve vyber projekt','Select a project first'));break}
   openProject(focusId,a==='timelineSite'); break
 case 'comparison':
   pop(t('Porovnání snímků','Compare snapshots'),`<p>${t('V otevřeném projektu ulož snímek A. Vyber jinou verzi v časové ose a ulož snímek B. Posuvníkem porovnej obě stránky.','Capture A in an open project. Choose another revision on the timeline and capture B. Drag the divider to compare both pages.')}</p>`,cancel()+(focusId?B('compareOpen',t('Otevřít projekt','Open project'),'open','main'):''))
   break
 case 'compareOpen':modal.close();if(focusId)openProject(focusId);break
 case 'support':pop('WebDeck',`<p>${t('Přidej složku s webem a spusť projekt. Časová osa otevře commit v dočasné složce. Zastavením projektu uvolníš prostředky.','Add a website folder and start the project. The timeline opens a commit in a temporary directory. Stop the project to release resources.')}</p>`,cancel());break
 default:return false
 }
 return true
}
document.addEventListener('keydown',e=>{if(e.ctrlKey&&e.key.toLowerCase()==='k'&&!modal.open&&$('#find')){e.preventDefault();$('#find').select()}})
return {show,action}
})()
