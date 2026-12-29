// History inspection and in-memory viewport comparisons.
const fold=value=>String(value??'').normalize('NFD').replace(/\p{M}/gu,'').toLowerCase()
const hasStar=(id,hash)=>config.favorites?.[id]?.includes(hash)===true
function starButton(id,hash){
 const saved=hasStar(id,hash)
 const title=saved?t('Odebrat z oblíbených','Remove from favorites'):t('Přidat do oblíbených','Add to favorites')
 return btn('star','star',title,'',`class="star" data-hash="${hash}" aria-pressed="${saved}"`)
}
function updateStars(m){
 config.favorites??={}
 config.favorites[m.id]=m.favorites||[]
 if(selected!==m.id)return
 const track=$('.track'),x=track?.scrollLeft
 if(track){
    drawTimeline()
    $('.track').scrollLeft=x
 }
 const old=modal.querySelector('.star')
 if(old)old.outerHTML=starButton(m.id,old.dataset.hash)
}
function openDetails(id,hash){
 const c=repo(id).byHash?.get(hash)
 if(!c)return
 const from=t('Porovnat s rodičem','Compare with parent')
 const parents=c.parents.length>1?`<label class="basePick">${from}<select id="baseCommit">${c.parents.map((p,i)=>{
    const row=repo(id).byHash.get(p)
    return `<option value="${p}">${i+1} · ${p.slice(0,7)} · ${esc(row?.msg||'')}</option>`
 }).join('')}</select></label>`:''
 const ref=c.labels.map(r=>r.name).join(' · ')
 const title=t('Změny v commitu','Commit changes')
 const copy=t('Kopírovat celý hash','Copy full hash')
 const start=t('Otevřít verzi','Preview version')
 const body=`<section class="fileView" data-id="${id}" data-hash="${hash}">
 <div class="detailHeading">${starButton(id,hash)}<h3>${esc(c.msg)}</h3></div>
 <div class="muted">${esc(c.author)} · ${stamp(c,true)}${ref?' · '+esc(ref):''}</div>
 <div class="row objectId"><input id="objectId" aria-label="Git hash" readonly value="${hash}">${btn('copyHash','copy',copy,copy)}</div>
 ${parents}<div id="diffView" aria-live="polite"></div></section>`
 pop(title,body,`<span class="note">${t('Prohlížení souborů nespouští web.','Inspecting files does not start the site.')}</span><div class="grow"></div>${btn('openDetailsVersion','play',start,start,`class="primary" data-hash="${hash}"`)}`)
 loadChanges()
}
function loadChanges(){
 const panel=modal.querySelector('.fileView')
 if(!panel)return
 const id=+panel.dataset.id,hash=panel.dataset.hash
 const parent=$('#baseCommit')?.value||repo(id).byHash.get(hash)?.parents[0]||''
 panel.dataset.parent=parent
 $('#diffView').innerHTML=`<p>${t('Načítám seznam souborů…','Loading files…')}</p>`
 send('changes',{id,hash,parent})
}
function showChanges(m){
 const panel=modal.querySelector('.fileView')
 if(!modal.open||!panel||+panel.dataset.id!==m.id||panel.dataset.hash!==m.hash||panel.dataset.parent!==m.parent)return
 const box=$('#diffView')
 if(m.error){box.innerHTML=`<p>${esc(errorText(m.error))}</p>`;return}
 const counts={A:0,M:0,D:0}
 for(const [code] of m.files)counts[code in counts?code:'M']++
 const labels={A:t('Přidáno','Added'),M:t('Změněno','Modified'),D:t('Odstraněno','Deleted')}
 const heading=t('Hledat soubor','Find a file')
 box.innerHTML=`<div class="row fileTools">
 ${Object.entries(labels).map(([key,title])=>`<span class="fileStat kind-${key}">${title} <b>${counts[key]}</b></span>`).join('')}
 <div class="grow"></div><label class="search">${icon('search')}<input id="fileQuery" aria-label="${heading}" placeholder="${heading}"></label></div><div class="files"></div>`
 const paint=()=>{
    const query=fold($('#fileQuery').value.trim())
    const matches=m.files.filter(([,path])=>fold(path).includes(query))
    const more=matches.length-300
    box.querySelector('.files').innerHTML=matches.slice(0,300).map(([code,path])=>{
       const key=code in labels?code:'M'
       return `<div class="row"><i class="kind-${key}" title="${labels[key]}">${key}</i><code>${esc(path)}</code></div>`
    }).join('')+(more>0?`<p>${t('Dalších souborů','More files')} · ${more} · ${t('Upřesni hledání.','Narrow your search.')}</p>`:'')||
       `<p>${query?t('Nic nenalezeno','No matches'):t('Žádné změny souborů v této složce.','No file changes in this folder.')}</p>`
 }
 $('#fileQuery').oninput=paint
 paint()
}

// The reference belongs to one project and one running session. Neither image
// is written to the project, preferences, clipboard or a server.
let reference=null,shot=null,shotSequence=0
function compareButtons(id){
 const hasA=reference?.id===id
 const label=hasA?t('Porovnat A/B','Compare A/B'):t('Snímek A','Capture A')
 const hint=hasA?t('Porovnat snímek A s aktuálním pohledem','Compare A with this viewport'):t('Zachytit viditelnou část webu pro porovnání','Capture this viewport for comparison')
 const clear=t('Zahodit snímek A','Discard reference A')
 return btn('snap',hasA?'split':'camera',hint,label,`class="snap ${hasA?'pinned':''}" ${state(id).status!=='running'||shot?'disabled':''}`)+
    (hasA?btn('clearShot','close',clear,'','class="clearShot"'):'')
}
function refreshShot(){
 const group=$('#snapGroup')
 if(group)group.innerHTML=compareButtons(selected)
}
function clearShot(){
 reference=null
 if(shot)clearTimeout(shot.timer)
 shot=null;refreshShot()
}
function takeShot(id){
 if(shot||!attached||id!==selected||!nav.url||state(id).status!=='running'||state(id).pending)return toast(t('Počkej na načtení webu.','Wait for the site to finish loading.'))
 const token=++shotSequence
 const s=state(id)
 const row=repo(id).byHash?.get(s.hash)
 shot={id,token,key:attached,url:nav.url,hash:s.hash,description:row?.msg||t('Pracovní verze','Working tree'),time:new Date().toLocaleTimeString(config.lang==='en'?'en-GB':'cs-CZ')}
 shot.timer=setTimeout(()=>{if(shot?.token===token){shot=null;refreshShot();toast(errorText('captureFailed'))}},12000)
 refreshShot()
 send('snapshot',{id,token})
}
async function receiveShot(m){
 if(!shot||shot.token!==m.token||shot.id!==m.id)return
 const snap=shot
 const img=new Image()
 try{
    if(!m.png)throw Error()
    img.src='data:image/png;base64,'+m.png
    await img.decode()
    if(snap!==shot||snap.id!==selected||snap.url!==nav.url||snap.key!==attached||modal.open)return
    snap.img=img;snap.width=img.naturalWidth;snap.height=img.naturalHeight
    if(reference?.id===selected)showComparison(reference,snap)
    else{
       reference=snap
       toast(t('Snímek A je připravený. Změň verzi a klikni na Porovnat A/B.','Reference A is ready. Switch versions and select Compare A/B.'))
    }
 }catch{toast(errorText('captureFailed'))}
 finally{clearTimeout(snap.timer);if(shot===snap)shot=null;refreshShot()}
}
function showComparison(a,b){
 const label=(key,frame)=>{
    const page=new URL(frame.url)
    const name=frame.hash?frame.hash.slice(0,7):frame.description
    const info=frame.description+' · '+frame.width+' × '+frame.height+' · '+frame.time
    return `<div class="shotLabel" title="${esc(info)}"><strong>${key}</strong><b>${esc(name)}</b><span>${esc(page.pathname+page.search+page.hash)}</span></div>`
 }
 const different=a.width!==b.width||a.height!==b.height
 const slide=t('Posuvník','Slider'),pair=t('Vedle sebe','Side by side')
 const discard=t('Zahodit A','Discard A'),replace=t('Použít B jako A','Use B as A')
 pop(t('Porovnání snímků','Compare snapshots'),`<section id="compareView">
 <div class="compareHead">${label('A',a)}${label('B',b)}</div>
 <div id="compareSpace"><div id="pairFrame"><div id="layerA"></div><div id="layerB"></div><div class="divider" aria-hidden="true">‹ ›</div>
 <input id="reveal" type="range" min="0" max="100" step="1" value="50" aria-label="${t('Podíl snímku A','Reference A percentage')}"></div></div></section>`,
 `<div class="modeChoice">${btn('wipe','split',slide,slide)}${btn('pair','pair',pair,pair)}</div><span class="note grow">${different?t('Rozdílné rozměry','Different sizes'):a.width+' × '+a.height}</span>${btn('discardA','',discard,discard)}${btn('replaceA','',replace,replace,'class="primary"')}`)
 const view=$('#compareView'),frame=$('#pairFrame'),control=$('#reveal'),space=$('#compareSpace')
 a.img.alt='A';b.img.alt='B'
 $('#layerA').append(a.img)
 $('#layerB').append(b.img)
 let paired=different
 const fit=()=>{
    const ratio=a.width/a.height
    const width=Math.min(space.clientWidth,space.clientHeight*ratio)
    frame.style.width=paired?'100%':width+'px'
    frame.style.height=paired?'100%':width/ratio+'px'
 }
 const mode=usePair=>{
    paired=usePair;frame.classList.toggle('paired',paired)
    view.parentElement.querySelector('[data-a="wipe"]').setAttribute('aria-pressed',String(!paired))
    view.parentElement.querySelector('[data-a="pair"]').setAttribute('aria-pressed',String(paired))
    control.disabled=paired
    fit()
 }
 const update=()=>frame.style.setProperty('--pos',control.value+'%')
 control.oninput=update
 // Use the entire viewport as the drag surface, including touch and pen.
 const reveal=e=>{
    const rect=frame.getBoundingClientRect()
    control.value=Math.round(100*(e.clientX-rect.left)/rect.width)
    update()
 }
 control.onpointerdown=e=>{e.preventDefault();control.focus();control.setPointerCapture(e.pointerId);reveal(e)}
 control.onpointermove=e=>{if(control.hasPointerCapture(e.pointerId))reveal(e)}
 const resize=new ResizeObserver(fit);resize.observe(space)
 modal.querySelector('[data-a="wipe"]').onclick=()=>mode(false)
 modal.querySelector('[data-a="pair"]').onclick=()=>mode(true)
 modal.querySelector('[data-a="replaceA"]').onclick=()=>{reference=b;modal.close();refreshShot()}
 modal.querySelector('[data-a="discardA"]').onclick=()=>{clearShot();modal.close()}
 modal.addEventListener('close',()=>{
    resize.disconnect()
    if(modal.contains(view))modal.replaceChildren()
 },{once:true})
 mode(different)
}
