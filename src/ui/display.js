// Only the app shell owns these controls. They stay outside the website.
let full=false,zoom=100,menuPinned=false,displayTimer
document.body.insertAdjacentHTML('beforeend',
   '<section id="viewPanel" hidden></section>')
const viewPanel=$('#viewPanel')

function overlayRegions(view,scale){
 if(viewPanel.hidden)return []
 const r=viewPanel.getBoundingClientRect()
 if(r.left>=view.right||r.right<=view.left||r.top>=view.bottom||r.bottom<=view.top)return []
 return [[r.left-view.left,r.top-view.top,r.right-view.left,r.bottom-view.top,24].map(n=>Math.round(n*scale))]
}
function closeDisplay(refresh=true){
 clearTimeout(displayTimer)
 menuPinned=false
 viewPanel.hidden=true
 $('[data-a="display"]')?.setAttribute('aria-expanded','false')
 if(refresh)layout()
}
function updateZoom(){
 const value=zoom+' %'
 if($('#zoomReadout'))$('#zoomReadout').textContent=zoom===100?'':value
 if(!viewPanel.hidden){
    $('#zoomValue').textContent=value
    $('[data-a="zoomOut"]').disabled=zoom<=25
    $('[data-a="zoomIn"]').disabled=zoom>=500
 }
}
function fadeDisplay(){
 clearTimeout(displayTimer)
 if(!menuPinned)displayTimer=setTimeout(()=>{if(!viewPanel.matches(':hover'))closeDisplay()},2600)
}
viewPanel.addEventListener('pointerleave',fadeDisplay)
document.addEventListener('pointerdown',e=>{
 if(!viewPanel.hidden&&!e.target.closest('#viewPanel,[data-a="display"]'))closeDisplay()
},true)
function showDisplay(pin){
 if(pin&&menuPinned){closeDisplay();return}
 if(!attached||modal.open)return
 menuPinned=pin
 const label=t('Přiblížení','Zoom'),reset=t('Obnovit 100 % (Ctrl+0)','Reset to 100% (Ctrl+0)')
 viewPanel.setAttribute('aria-label',label)
 viewPanel.style.top=(full?14:$('.bar').getBoundingClientRect().bottom+7)+'px'
 viewPanel.innerHTML=`<div class="zoomLine">${icon('search')}<b>${label}</b>
    ${btn('zoomOut','minus',t('Oddálit (Ctrl+−)','Zoom out (Ctrl+−)'))}
    <button id="zoomValue" data-a="zoomReset" aria-live="polite" title="${reset}" aria-label="${reset}"></button>
    ${btn('zoomIn','plus',t('Přiblížit (Ctrl++)','Zoom in (Ctrl++)'))}</div>
    ${pin?`<button data-a="zoomReset">${icon('refresh')}${t('Obnovit 100 %','Reset to 100%')}<kbd>Ctrl+0</kbd></button>
    <button data-a="fullscreen">${icon('fullscreen')}${t('Celá obrazovka','Full screen')}<kbd>F11</kbd></button>`:''}`
 viewPanel.hidden=false
 $('[data-a="display"]')?.setAttribute('aria-expanded','true')
 updateZoom()
 layout()
 fadeDisplay()
}
function displayAction(action){
 if(!selected||!attached||modal.open||state(selected).status!=='running')return
 if(action==='fullscreen'||action==='exit'){
    closeDisplay(false)
    send('fullscreen',{id:selected,enabled:action==='fullscreen'&&!full,label:t('Ukončit celou obrazovku (Esc)','Exit full screen (Esc)')})
 }else{
    const step={zoomIn:1,zoomOut:-1,zoomReset:0}[action]
    if(step===undefined)return
    send('zoom',{id:selected,step})
    if(!menuPinned)showDisplay(false)
 }
}
function applyFullscreen(enabled){
 closeDisplay(false)
 full=enabled
 document.documentElement.classList.toggle('full',enabled)
 layout()
}
