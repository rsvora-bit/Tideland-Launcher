import {mkdirSync, writeFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';

// NSIS Modern UI uses 164 × 314 sidebar and 150 × 57 header BMPs.
const output = fileURLToPath(new URL('../src-tauri/target/installer-art/', import.meta.url));
mkdirSync(output, {recursive: true});
const segmentDistance = (x,y,ax,ay,bx,by) => {
  const dx=bx-ax,dy=by-ay,t=Math.max(0,Math.min(1,((x-ax)*dx+(y-ay)*dy)/(dx*dx+dy*dy)));
  return Math.hypot(x-ax-t*dx,y-ay-t*dy);
};
function artwork(width,height,sidebar) {
  const stride=(width*3+3)&~3, pixels=Buffer.alloc(stride*height);
  const cx=sidebar?width*.5:width*.78,cy=sidebar?height*.32:height*.39,scale=sidebar?31:16;
  const lines=[[-.86,.25,0,-.8],[0,-.8,.86,.25],[-.47,.2,0,-.32],[0,-.32,.47,.2]];
  for(let y=0;y<height;y++)for(let x=0;x<width;x++){
    const u=x/width,v=y/height,grain=((Math.imul(x+19,73856093)^Math.imul(y+7,19349663))>>>0)%7-3;
    const glow=Math.max(0,1-Math.hypot(u-(sidebar?.5:.8),v-.33)*1.6);
    let rgb=[12+glow*13+grain,24+glow*25+grain,25+glow*23+grain];
    const px=(x-cx)/scale,py=(y-cy)/scale;
    let mark=lines.some(l=>segmentDistance(px,py,...l)<.055);
    for(const level of [.48,.77])if(Math.abs(px)<.94&&Math.abs(py-level-.105*Math.sin(px*4.5))<.055)mark=true;
    if(mark)rgb=[224,151,102];
    if(sidebar&&v>.55){
      const wave=Math.sin(u*7+v*5)*.045+Math.sin(u*3-v*9)*.055;
      const band=Math.abs(((v+wave)*17)%1-.5);
      if(band<.035)rgb=rgb.map((c,i)=>c+[13,19,17][i]);
    }
    const offset=(height-1-y)*stride+x*3;
    pixels[offset]=rgb[2];pixels[offset+1]=rgb[1];pixels[offset+2]=rgb[0];
  }
  const header=Buffer.alloc(54);
  header.write('BM');header.writeUInt32LE(54+pixels.length,2);header.writeUInt32LE(54,10);
  header.writeUInt32LE(40,14);header.writeInt32LE(width,18);header.writeInt32LE(height,22);
  header.writeUInt16LE(1,26);header.writeUInt16LE(24,28);header.writeUInt32LE(pixels.length,34);
  return Buffer.concat([header,pixels]);
}
writeFileSync(output+'/sidebar.bmp',artwork(164,314,true));
writeFileSync(output+'/header.bmp',artwork(150,57,false));
