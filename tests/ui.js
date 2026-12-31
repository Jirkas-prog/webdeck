
// Check computed text colors against painted ancestors, including muted and disabled labels.
function checkContrast(root) {
 const rgb=s=>s.match(/[\d.]+/g).map((v,i)=>Number(v)*(i<3&&s.startsWith('color(srgb ')?255:1))
 const lum=color=>rgb(color).slice(0,3).reduce((sum,v,i)=>{
   v/=255
   return sum+[.2126,.7152,.0722][i]*(v<=.04045?v/12.92:((v+.055)/1.055)**2.4)
 },0)
 for(const el of root.querySelectorAll('*')){
   if(!el.getClientRects().length||el.closest('svg')||(!['INPUT','SELECT'].includes(el.tagName)&&
       !Array.from(el.childNodes).some(n=>n.nodeType===3&&n.textContent.trim())))continue
   let parent=el
   while(parent.parentElement&&rgb(getComputedStyle(parent).backgroundColor)[3]===0)parent=parent.parentElement
   let bg=getComputedStyle(parent).backgroundColor
   const colors=[getComputedStyle(el).color]
   if(el.placeholder)colors.push(getComputedStyle(el,'::placeholder').color)
   for(const color of colors){
      const a=lum(color),b=lum(bg),ratio=(Math.max(a,b)+.05)/(Math.min(a,b)+.05)
      if(ratio<4.5)throw Error('Contrast '+el.tagName+'.'+el.className+' '+el.outerHTML.slice(0,120)+' '+color+' on '+bg+' '+ratio.toFixed(2))
   }
 }
}
async function smoke(){
 const messages=[],steps=[]
 window.chrome.webview.addEventListener('message',e=>{if(e.data.type!=='snapshot')messages.push(e.data)})
 const settle=()=>new Promise(r=>setTimeout(r,450))
 function click(key){const target=$(key);if(!target||target.disabled)throw Error(key);target.click()}
 async function wait(name,fn){
    const limit=Date.now()+(config.projects.length===1?45000:14000)
    while(!fn()){
      if(Date.now()>limit)throw Error(name)
      await new Promise(r=>setTimeout(r,85))
    }
    steps.push(name)
 }
 async function checkLayer(name,site=true){
    await settle()
    const r=site?$('#viewport').getBoundingClientRect():{left:0,top:0,right:innerWidth,bottom:innerHeight}
    const expected=[r.left,r.top,r.right,r.bottom].map(n=>Math.round(n*devicePixelRatio))
    const start=messages.length
    send('layer')
    const layer=()=>messages.slice(start).find(m=>m.type==='layer')
    await wait(name,layer)
    if(layer().bounds.some((n,i)=>Math.abs(n-expected[i])>Math.ceil(devicePixelRatio)))
       throw Error(name+' expected '+expected+' but top window covers '+layer().bounds)
 }
 async function checkTimer(expected) {
    await settle()
    const offset=messages.length
    send('timer')
    const result=()=>messages.slice(offset).find(m=>m.type==='timer')
    await wait(expected===null?'no idle polling':'timer '+expected+' ms',result)
    if(result().ms!==expected)throw Error('Unexpected polling interval '+result().ms)
 }
 async function checkDisplay(){
    await checkTimer(1000)
    const url=nav.url,port=state(selected).port
    const before=[innerWidth,innerHeight]
    click('nav [data-a="display"]')
    if(viewPanel.hidden||!viewPanel.innerText.includes(config.lang==='cs'?'Přiblížení':'Zoom'))throw Error('Missing zoom controls')
    checkContrast(viewPanel)
    click('[data-a="zoomIn"]')
    await wait('zoom in with percentage',()=>zoom>100&&$('#zoomReadout').textContent===zoom+' %')
    click('[data-a="zoomOut"]')
    await wait('zoom out',()=>zoom===100)
    click('[data-a="zoomOut"]')
    await wait('zoom below default',()=>zoom<100)
    click('#zoomValue')
    await wait('reset zoom',()=>zoom===100&&!$('#zoomReadout').textContent)
    click('#viewPanel [data-a="fullscreen"]')
    await wait('fullscreen menu',()=>full&&viewPanel.hidden&&$('.bar').offsetHeight===0&&$('#drawer').offsetHeight===0)
    await checkLayer('full monitor preview')
    await checkTimer(80)
    receive({type:'shortcut',command:'fullscreen'})
    await wait('restore window and timeline',()=>!full&&innerWidth===before[0]&&innerHeight===before[1]&&$('.track').offsetHeight)
    click('nav [data-a="fullscreen"]')
    await wait('fullscreen toolbar',()=>full)
    receive({type:'shortcut',command:'exit'})
    await wait('exit keeps running page',()=>!full&&nav.url===url&&state(selected).port===port)
    await checkLayer('restored preview in front')
 }
 function checkOrder(){
    const items=[...document.querySelectorAll('.track .tile[data-hash]')]
    const h=repo(selected)
    if(items.some((item,i)=>i>0&&(item.getBoundingClientRect().left<=items[i-1].getBoundingClientRect().left||
       Number(h.byHash.get(item.dataset.hash).time)>Number(h.byHash.get(items[i-1].dataset.hash).time))))
       throw Error('Expected newest at the left')
    steps.push('newest commits on the left')
 }
 try{
    await wait('configuration loaded',()=>config.projects.length)
    if(config.projects.length===1){
       const id=config.projects[0].id
       await wait('configured library',()=>repo(id).commits.length>=2)
       const loaded=()=>messages.filter(m=>m.type==='loaded'&&m.success&&m.url?.startsWith('http://127.0.0.1:')).length
       if(window.partialFixture){
          const first=repo(id).refs.find(r=>r.name==='milestone/start').hash
          click('#recent [data-a="history"]')
          click('.inspect[data-hash="'+first+'"]')
          await wait('inspect incomplete root without preview',()=>modal.open&&document.querySelectorAll('.files .kind-A').length===2)
          if(active(id)||loaded())throw Error('Inspection started server')
          click('dialog [data-a="cancel"]')
          click('nav [data-a="library"]')
       }
       click('.card [data-a="run"]')
       await wait('local site',()=>state(id).status==='running'&&loaded()&&nav.url)
       await checkLayer('homepage in front')
       click('[data-a="toggle"]')
       await wait('all commits',()=>document.querySelectorAll('.tile').length===repo(id).commits.length+1)
       checkOrder()
       const h=repo(id)
       const pick=async (key,hash,name)=>{
          const n=loaded()
          click(key)
          await wait(name,()=>state(id).hash===hash&&state(id).status==='running'&&nav.url&&loaded()>n&&!nav.back)
       }
       const choose=key=>{
          $('#scope').value=key
          if($('#scope').value!==key)throw Error('Missing scope '+key)
          $('#scope').dispatchEvent(new Event('change',{bubbles:true}))
       }
       const tile=hash=>'.tile[data-hash="'+hash+'"]'
       if(window.verifyMerge){
          const merge=h.byHash.get(window.verifyMerge)
          if(!merge||merge.parents.length!==2)throw Error('Expected a two-parent merge')
          if(h.all.some(c=>typeof c.local==='boolean')){
             choose('local')
             const present=h.all.filter(c=>c.local)
             if(document.querySelectorAll('.tile[data-hash]').length!==present.length||!present.every(c=>$(tile(c.hash))))throw Error('Local filter')
             steps.push('available on disk '+present.length)
          }
          choose('merges')
          await pick(tile(merge.hash),merge.hash,'selected real merge')
          for(const [i,hash] of merge.parents.entries()){
             const n=loaded()
             const before=state(id).port,original=nav.url
             click('[data-a="parent"][data-hash="'+hash+'"]')
             await wait('real parent '+i,()=>
                (state(id).hash===hash&&state(id).status==='running'&&nav.url&&loaded()>n)||
                (state(id).issue?.hash===hash&&state(id).issue.error==='partial'&&$('.switchBar.failed')))
             if(state(id).issue){
                if(state(id).hash!==merge.hash||state(id).port!==before||nav.url!==original||loaded()!==n)throw Error('Lost original page')
                if(state(id).issue.offer){
                   click('[data-a="download"]')
                   if(!modal.open||!modal.innerText.includes(hash.slice(0,7)))throw Error('Missing confirmation')
                   click('dialog [data-a="cancel"]')
                }
                click('[data-a="cancelSwitch"]')
                await wait('retained real merge after missing objects',()=>!state(id).issue&&state(id).hash===merge.hash)
                continue
             }
             await pick('[data-a="mergeBack"]',merge.hash,'back from real parent '+i)
          }
          await pick('[data-a="latest"]','','working after real merge')
       }
       if(window.partialFixture){
          const first=h.refs.find(r=>r.name==='milestone/start').hash
          const original=nav.url,port=state(id).port,n=loaded()
          if(h.byHash.get(first).local!==false)throw Error('Missing fixture objects were not detected')
          click(tile(first))
          await wait('missing files preserve working site',()=>state(id).issue?.offer?.count===2&&$('.switchBar.failed'))
          if(state(id).port!==port||nav.url!==original||loaded()!==n)throw Error('Replaced page on failure')
          click('[data-a="download"]')
          if(!modal.open||!modal.innerText.includes('origin')||!modal.innerText.includes('local files'))throw Error('Missing source')
          click('dialog [data-a="cancel"]')
          if(state(id).pending||!state(id).issue)throw Error('Cancel started a fetch')
          click('[data-a="download"]')
          await pick('dialog [data-a="retrieve"]',first,'retrieve only selected snapshot')
          await wait('offline filter refreshed',()=>repo(id).byHash.get(first)?.local===true)
          await pick('[data-a="latest"]','','return from fetched snapshot')
          send('testDone',{ok:true,steps,port:state(id).port})
          return
       }
       if(project(id).name==='BranchLab'&&h.refs.some(r=>r.name==='experiment/night')){
          await checkDisplay()
          const count=()=>document.querySelectorAll('.tile[data-hash]').length
          const assertFits=key=>{
             const el=$(key)
             if(!el||el.scrollWidth>el.clientWidth+1)throw Error('Overflow '+key)
          }
          assertFits('nav.bar')
          if(!$('.snap').title.includes(config.lang==='cs'?'Zachytit':'Capture'))throw Error('Capture translation')
          if(h.all.length!==8||count()!==7||h.refs.filter(r=>r.kind==='tags').length!==3)throw Error('Missing references')
          $('#filter').value='vyres konflikt'
          $('#filter').dispatchEvent(new Event('input',{bubbles:true}))
          if(count()!==1||!$(tile(h.head)))throw Error('Accent-insensitive search')
          click('.version .star')
          await wait('saved favorite',()=>hasStar(id,h.head))
          choose('favorites')
          if(count()!==1||!$(tile(h.head)))throw Error('Favorites scope')
          choose('head')
          const lagoon=h.byHash.get(h.refs.find(r=>r.name==='milestone/lagoon').hash)
          $(tile(lagoon.hash)).closest('.version').querySelector('.inspect').click()
          await wait('file list for first parent',()=>modal.open&&$('.files code')?.textContent==='theme.css')
          assertFits('.fileTools')
          if($('.poptitle h2').textContent!==(config.lang==='cs'?'Změny v commitu':'Commit changes'))throw Error('Details translation')
          await settle()
          checkContrast(modal)
          send('capture',{detail:true})
          await settle()
          $('#baseCommit').value=lagoon.parents[1]
          $('#baseCommit').dispatchEvent(new Event('change',{bubbles:true}))
          await wait('file list for second parent',()=>$('.files code')?.textContent==='index.html')
          $('#fileQuery').value='missing'
          $('#fileQuery').dispatchEvent(new Event('input',{bubbles:true}))
          if($('.files code')||state(id).hash||state(id).pending||$('#objectId').value!==lagoon.hash)throw Error('Commit inspection')
          click('dialog [data-a="cancel"]')
          choose('merges')
          if(count()!==2)throw Error('Merge count')
          const merge=h.byHash.get(h.head)
          await pick(tile(merge.hash),merge.hash,'resolved conflict')
          click('[data-a="pause"]')
          await wait('pause for timeline',()=>state(id).status==='paused')
          if($('.parents').scrollWidth>$('.parents').clientWidth||$('.historyHead').scrollWidth>$('.historyHead').clientWidth)throw Error('Timeline overflow')
          await new Promise(r=>setTimeout(r,300))
          checkContrast(document)
          send('capture')
          await new Promise(r=>setTimeout(r,400))
          await pick('nav [data-a="run"]',merge.hash,'resume merge')
          for(let index=0;index<2;index++){
             const parent=merge.parents[index]
             await pick('[data-a="parent"][data-hash="'+parent+'"]',parent,'merge parent '+index)
             await pick('[data-a="mergeBack"]',merge.hash,'return to merge '+index)
          }
          choose('first')
          if(count()!==5)throw Error('First-parent count '+count())
          choose('tags')
          checkOrder()
          if(count()!==3)throw Error('Tag count')
          const tag=h.refs.find(r=>r.name==='milestone/lagoon')
          $('#filter').value='milestone/lagoon'
          $('#filter').dispatchEvent(new Event('input',{bubbles:true}))
          if(count()!==1)throw Error('Tag search')
          await pick(tile(tag.hash),tag.hash,'annotated tag')
          choose('heads/experiment/night')
          const variant=h.refs.find(r=>r.name==='experiment/night')
          await settle()
          click('nav [data-a="snap"]')
          await wait('capture lagoon snapshot',()=>reference?.hash===tag.hash&&!shot)
          assertFits('nav.bar')
          await pick(tile(variant.hash),variant.hash,'unmerged variant')
          await settle()
          click('nav [data-a="snap"]')
          await wait('compare night snapshot',()=>modal.open&&$('#layerA img')?.naturalWidth&&$('#layerB img')?.naturalWidth)
          await checkLayer('comparison above preview',false)
          if($('#layerA img').src===$('#layerB img').src)throw Error('Identical images')
          if($('#pairFrame.paired'))throw Error('Unstable viewport at merge boundary')
          assertFits('dialog .popfoot')
          click('dialog [data-a="pair"]')
          if(!$('#pairFrame.paired')||!$('#reveal').disabled)throw Error('Paired layout')
          click('dialog [data-a="wipe"]')
          $('#reveal').value='77'
          $('#reveal').dispatchEvent(new Event('input',{bubbles:true}))
          if($('#pairFrame').style.getPropertyValue('--pos')!=='77%')throw Error('Slider')
          await settle()
          checkContrast(document)
          send('capture',{compare:true})
          await settle()
          click('dialog [data-a="replaceA"]')
          await wait('replace reference',()=>!modal.open&&reference.hash===variant.hash)
          click('nav [data-a="size"]')
          await checkLayer('phone in front after comparison')
          click('nav [data-a="snap"]')
          await wait('phone and desktop side by side',()=>modal.open&&$('#pairFrame.paired')&&$('#layerA img').naturalWidth>$('#layerB img').naturalWidth)
          click('dialog [data-a="cancel"]')
          await wait('close retains reference',()=>!$('#compareView')&&reference?.hash===variant.hash)
          click('nav [data-a="size"]')
          click('[data-a="clearShot"]')
          if(reference)throw Error('Discard reference')
          await pick('[data-a="latest"]','','working after unmerged')
          if($('#scope').value!=='head'||count()!==7)throw Error('Working tree scope')
          choose('all')
          if(count()!==8)throw Error('All branches count')
          choose('head')
       }
       const old=repo(id).commits[1].hash
       let count=loaded()
       click('.tile[data-hash="'+old+'"]')
       await wait('previous snapshot',()=>state(id).hash===old&&state(id).status==='running'&&nav.url&&loaded()>count&&!nav.back)
       count=loaded()
       click('[data-a="latest"]')
       await wait('working site',()=>!state(id).hash&&state(id).status==='running'&&nav.url&&loaded()>count&&!nav.back)
       send('testDone',{ok:true,steps,commits:repo(id).commits.length,port:state(id).port,language:config.lang,scale:devicePixelRatio})
       return
    }
    await wait('library',()=>project(1)&&$('.card')&&repo(1).commits.length===2)
    await checkTimer(null)
    click('[data-a="settings"]')
    if($('#theme').value!=='system')throw Error('Missing system default')
    for(const mode of ['light','dark']){
       $('#theme').value=mode
       click('[data-a="prefs"]')
       await wait('saved '+mode,()=>!modal.open&&config.theme===mode&&document.documentElement.dataset.theme===mode)
       await settle()
       checkContrast(document)
       click('[data-a="settings"]')
       await settle()
       checkContrast(modal)
       if($('#theme').value!==mode)throw Error('Appearance was not saved')
    }
    $('#lang').value='en';click('[data-a="prefs"]')
    await wait('english',()=>!modal.open&&$('h1')?.firstChild?.textContent.trim()==='My projects'&&$('h1 .count')?.textContent==='2')
    await wait('history ready',()=>repo(1).commits.length===2)
    document.querySelectorAll('.path').forEach((el,i)=>el.textContent='D:\\Sites\\'+project(i+1).name)
    await new Promise(r=>setTimeout(r,350))
    send('capture')
    await new Promise(r=>setTimeout(r,450))
    click('[data-a="add"]')
    $('#name').value='Sample'
    $('#root').value=project(2).root
    $('#port').value='70000'
    click('[data-a="save"]')
    await wait('bad port rejected',()=>modal.querySelector('.issue'))
    $('#port').value='18490'
    $('#root').value=project(2).root+'-extra'
    click('[data-a="save"]')
    await wait('added project',()=>!modal.open&&config.projects.length===3)
    click('article:last-of-type [data-a="edit"]')
    click('[data-a="remove"]')
    click('[data-a="confirmRemove"]')
    await wait('removed from library',()=>!modal.open&&config.projects.length===2)
    click('.card [data-a="run"]')
    await wait('first server',()=>state(1).status==='running'&&messages.some(m=>m.type==='loaded'&&m.success)&&nav.url)
    await checkLayer('first homepage in front')
    $('#url').value='/index.html?more=1'
    $('#url').dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true}))
    await wait('local path',()=>nav.url?.endsWith('?more=1')&&nav.back)
    click('[data-a="back"]')
    await wait('back to first page',()=>nav.url?.endsWith('/')&&!nav.back&&nav.forward)
    click('[data-a="forward"]')
    await wait('forward navigation',()=>nav.url?.endsWith('?more=1')&&nav.back)
    click('[data-a="home"]')
    await wait('home returns to entry page',()=>nav.url?.endsWith('/')&&nav.back)
    await checkLayer('homepage in front after Home')
    click('[data-a="back"]')
    await wait('back from home',()=>nav.url?.endsWith('?more=1')&&nav.forward)
    click('[data-a="toggle"]')
    await wait('timeline',()=>document.querySelectorAll('.tile').length===3)
    checkOrder()
    await checkDisplay()
    await checkLayer('preview above open timeline')
    const original=nav.url,port=state(1).port
    click('.version:last-child .tile')
    click('[data-a="cancelSwitch"]')
    await wait('cancel preserves route and port',()=>!state(1).pending&&!state(1).hash&&state(1).port===port&&nav.url===original)
    click('.version:last-child .tile')
    await wait('old commit',()=>state(1).hash===repo(1).commits[1].hash&&state(1).status==='running'&&nav.url?.endsWith('?more=1')&&!nav.back)
    click('[data-a="latest"]')
    await wait('back to files',()=>!state(1).hash&&state(1).status==='running')
    await wait('working navigation',()=>nav.url?.endsWith('?more=1'))
    $('#url').value='/draft.html'
    $('#url').dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true}))
    await wait('draft route',()=>messages.some(m=>m.type==='loaded'&&m.http===200&&m.url.endsWith('/draft.html')))
    click('.version:last-child .tile')
    await wait('unavailable route goes home',()=>state(1).hash&&messages.some(m=>m.http===404&&m.url.endsWith('/draft.html'))&&nav.url?.endsWith('/'))
    click('[data-a="latest"]')
    await wait('working after fallback',()=>!state(1).hash&&state(1).status==='running'&&nav.url)
    click('[data-a="pause"]')
    await wait('pause',()=>state(1).status==='paused')
    await checkLayer('pause hides preview',false)
    click('nav [data-a="run"]')
    await wait('resume',()=>state(1).status==='running')
    await checkLayer('resumed preview in front')
    click('[data-a="library"]')
    click('article[data-id="2"] [data-a="run"]')
    await wait('two servers',()=>state(2).status==='running'&&state(1).status==='running'&&state(1).port!==state(2).port)
    await wait('second preview ready',()=>nav.url?.includes(':'+state(2).port+'/'))
    await checkLayer('second homepage in front')
    const secondHome=nav.url
    if(!secondHome.endsWith('/?lang=cs'))throw Error('Missing start query')
    click('[data-a="home"]')
    await wait('Home scrolls existing start page to top',()=>nav.url===secondHome+'#returned-to-top')
    if(messages.filter(m=>m.type==='loaded'&&m.url===secondHome).length>1)throw Error('Home reloaded the page')
    click('nav [data-a="snap"]')
    await wait('second project snapshot',()=>reference?.id===2)
    click('nav [data-a="stop"]')
    await wait('stop only second and discard image',()=>state(2).status==='off'&&state(1).status==='running'&&!reference)
    click('[data-a="library"]');click('[data-a="stopAll"]')
    await wait('all stopped',()=>!active(1)&&!active(2))
    click('.card [data-a="run"]')
    await wait('restart',()=>state(1).status==='running')
    click('[data-a="toggle"]')
    await wait('timeline reopened',()=>document.querySelectorAll('.tile').length===3)
    click('.version:last-child .tile')
    await wait('history before exit',()=>state(1).hash&&state(1).status==='running')
    click('[data-a="pause"]')
    await wait('paused before exit',()=>state(1).status==='paused')
    send('testDone',{ok:true,steps,port:state(1).port})
 }catch(err){
    send('testDone',{ok:false,error:String(err),steps,states,html:app.innerText.slice(0,200),last:messages.slice(-3)})
 }
}
smoke()
