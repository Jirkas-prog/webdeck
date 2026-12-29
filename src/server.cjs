// Started only inside the private Windows job. No package install or --open.
const fs=require('node:fs'),path=require('node:path'),http=require('node:http')
const { pathToFileURL }=require('node:url')
const [kind,work,portText,modules,startPath]=process.argv.slice(1)
const port=Number(portText), host='127.0.0.1',root=process.cwd()
// The socket can accept connections while the first Vite render still fails.
// Check the configured entry page before retiring a working preview.
function ready(){
 const fail=reason=>{
   fs.writeFileSync(path.join(work,'http-failure'),'failed')
   console.error('Entry page failed:',reason)
   process.exit(1)
 }
 const url=new URL(startPath,'http://'+host+':'+port)
 if(url.origin!=='http://'+host+':'+port)return fail('Invalid origin')
 const request=http.get({host,port,path:url.pathname+url.search,agent:false},res=>{
    res.on('error',e=>fail(e.message))
    res.on('end',()=>{
       if(res.statusCode<200||res.statusCode>=400)return fail('HTTP '+res.statusCode)
       fs.writeFileSync(path.join(work,'ready'),'ready')
    })
    res.resume()
 })
 request.setTimeout(60000,()=>request.destroy(new Error('Timeout')))
 request.on('error',e=>fail(e.message))
}
const mime={html:'text/html; charset=utf-8',js:'text/javascript',mjs:'text/javascript',css:'text/css',json:'application/json',svg:'image/svg+xml',ico:'image/x-icon',png:'image/png',jpg:'image/jpeg',jpeg:'image/jpeg',webp:'image/webp',avif:'image/avif',mp4:'video/mp4',webm:'video/webm',woff:'font/woff',woff2:'font/woff2',wasm:'application/wasm',gif:'image/gif',txt:'text/plain',pdf:'application/pdf',xml:'text/xml',webmanifest:'application/manifest+json'}
function staticSite(){
 const base=fs.realpathSync(root)
 const server=http.createServer((req,res)=>{
   const stop=code=>{res.writeHead(code);res.end()}
   if(req.method!=='GET'&&req.method!=='HEAD')return stop(405)
   if(req.headers.host!==host+':'+port)return stop(403)
   try{
    const rel=decodeURIComponent(new URL(req.url,'http://'+host).pathname).slice(1)
    if(/[\\:\0]/.test(rel)||rel.split('/').some(s=>s.startsWith('.')||s==='node_modules'))return stop(403)
    let target=path.resolve(base,rel)
    if(fs.statSync(target).isDirectory())target=path.join(target,'index.html')
    target=fs.realpathSync(target)
    if(!target.startsWith(base+path.sep))return stop(403)
    const stat=fs.statSync(target)
    if(!stat.isFile())return stop(404)
    const h={'Content-Type':mime[path.extname(target).slice(1).toLowerCase()]||'application/octet-stream','Cache-Control':'no-store','Content-Length':stat.size,'Accept-Ranges':'bytes'}
    let start=0,end=stat.size-1
    const range=/^bytes=(\d+)-(\d*)$/.exec(req.headers.range||'')
    if(range){
      start=Number(range[1]);if(range[2])end=Math.min(end,Number(range[2]))
      if(start>end)return stop(416)
      h['Content-Range']='bytes '+start+'-'+end+'/'+stat.size;h['Content-Length']=end-start+1
    }
    res.writeHead(range?206:200,h)
    if(req.method==='HEAD'||!stat.size)return res.end()
    fs.createReadStream(target,{start,end}).on('error',()=>res.destroy()).pipe(res)
   }catch{stop(404)}
 })
 server.listen(port,host,ready)
}
async function vite(){
 const {createServer}=await import(pathToFileURL(path.join(modules,'vite/dist/node/index.js')).href)
 const cacheDir=path.join(work,'vite-cache')
 const server=await createServer({root,cacheDir,clearScreen:false,server:{host,port,strictPort:true,open:false,fs:{strict:true,allow:[root,modules,cacheDir]}}})
 await server.listen()
 const addr=server.httpServer.address()
 if(addr.address!==host||addr.port!==port||server.config.server.https)throw Error('Use an HTTP localhost Vite configuration with the requested port.')
 ready()
}
if(kind==='Vite')vite().catch(e=>{console.error(e);process.exit(1)})
else staticSite()
