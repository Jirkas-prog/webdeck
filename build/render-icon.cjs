// Render the original vector artwork into Windows icon sizes with Node and sharp.
const fs=require('node:fs'),path=require('node:path'),sharp=require('sharp');
const sizes=[16,20,24,32,40,48,64,96,128,256];
const file=f=>path.join(__dirname,f);
const raster=n=>sharp(file('app.svg')).resize(n,n).png().toBuffer();
(async()=>{
 const icons=await Promise.all(sizes.map(raster)),table=Buffer.alloc(6+16*sizes.length);
 table.writeUInt16LE(1,2);table.writeUInt16LE(sizes.length,4);
 let offset=table.length;
 icons.forEach((data,i)=>{
   const p=6+16*i;
   table[p]=table[p+1]=sizes[i]%256;
   table.writeUInt16LE(1,p+4);table.writeUInt16LE(32,p+6);
   table.writeUInt32LE(data.length,p+8);table.writeUInt32LE(offset,p+12);
   offset+=data.length;
 });
 fs.writeFileSync(file('app.ico'),Buffer.concat([table,...icons]));
 fs.writeFileSync(file('app.png'),await raster(512));
})();
