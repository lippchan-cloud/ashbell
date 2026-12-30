// Optional regeneration with Node, sharp and macOS iconutil.
const sharp = require('sharp'), fs = require('node:fs');
const dir='target/Ashbell.iconset';
fs.mkdirSync(dir,{recursive:true});
(async()=>{
  const png = size => sharp("packaging/icon.svg").resize(size).png().toBuffer();
  for (const size of [16,32,128,256,512]){
     for (const n of [1,2])fs.writeFileSync(dir+'/icon_'+size+'x'+size+(n===1?'':'@2x')+'.png',await png(n*size));
  }
  const dims=[16,32,48,64,128,256], pieces=[];
  let head=Buffer.alloc(6+16*dims.length), pos=head.length;
  head.writeUInt16LE(1,2);head.writeUInt16LE(dims.length,4);
  for(let i=0;i<dims.length;i++){
     let size=dims[i],off=6+16*i;
     let b=await png(size);
     head[off]=head[off+1]=size%256;head.writeUInt16LE(1,off+4);head.writeUInt16LE(32,off+6);
     head.writeUInt32LE(b.length,off+8);head.writeUInt32LE(pos,off+12);
     pos+=b.length;pieces.push(b);
  }
  fs.writeFileSync('packaging/ashbell.ico',Buffer.concat([head,...pieces]));
  require('node:child_process').execFileSync('iconutil',['-c','icns',dir,'-o','packaging/Ashbell.icns']);
})();
