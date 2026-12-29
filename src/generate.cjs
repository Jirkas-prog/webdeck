// Node 24 supports TypeScript. Resolve relative extensionless imports and
// the src alias used by the project's Bun-based media generators.
const fs=require('node:fs'),path=require('node:path')
const {fileURLToPath,pathToFileURL}=require('node:url')
const [script,source]=process.argv.slice(1)
if(script.endsWith('generate-delivery-media.mjs') && source!==process.cwd()){
 const folder='public/media/delivery',live=path.join(source,folder)
 fs.mkdirSync(folder,{recursive:true})
 // These names encode the recipe and original file digest.
 if(fs.existsSync(live)) for(const item of fs.readdirSync(live,{withFileTypes:true})){
  if(item.isFile() && /^[a-f0-9]{16}-\d+\.webp$/.test(item.name))
   fs.copyFileSync(path.join(live,item.name),path.join(folder,item.name))
 }
}
require('node:module').registerHooks({resolve(id,ctx,next){
 let name=id
 if(id.startsWith('@/'))name=pathToFileURL(path.resolve('src',id.slice(2))).href
 if((name.startsWith('.')||name.startsWith('file:'))&&ctx.parentURL){
  const url=new URL(name,ctx.parentURL)
  if(!path.extname(url.pathname)&&fs.existsSync(fileURLToPath(url)+'.ts'))name=url.href+'.ts'
 }
 return next(name,ctx)
}})
import(pathToFileURL(path.resolve(script)).href).catch(e=>{console.error(e);process.exit(1)})
