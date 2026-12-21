// Original 40 x 44 pixel props. Regenerate with node packaging/export_season_scenes.mjs.
import { writeFileSync } from 'node:fs'
const root = new URL('../apps/fx/src/seasonal_mascot/',import.meta.url)
const frames = new Map()
let buf
function frame(name){
  if(frames.has(name)) throw new Error(name)
  buf=Buffer.alloc(40*44*4)
  frames.set(name,buf)
}
const ink='33253f', cream='fff3cc', blue='46ccec', white='ffffff',pink='ff699b',gold='ffca54',green='8dd960',wood='ac6034'
function dot(x,y,c,a=255){
  x=Math.round(x);y=Math.round(y)
  if(x<0||x>=40||y<0||y>=44)return
  const p=4*(40*y+x)
  for(let i=0;i<3;i++)buf[p+i]=Math.round(parseInt(c.slice(i*2,i*2+2),16)*a/255)
  buf[p+3]=a
}
function oval(x,y,w,h,c,a){
  for(let i=-Math.floor(w);i<=w;i++)for(let j=-Math.floor(h);j<=h;j++)
    if((i/w)**2+(j/h)**2<=1)dot(x+i,y+j,c,a)
}
function box(x,y,w,h,c,a){
  for(let i=0;i<w;i++)for(let j=0;j<h;j++)dot(x+i,y+j,c,a)
}
function line(x,y,u,v,c,r=1){
  const n=Math.max(Math.abs(u-x),Math.abs(v-y),1)
  for(let i=0;i<=n;i++)box(x+(u-x)*i/n,y+(v-y)*i/n,r,r,c)
}
function ring(x,y,w,h,c,a){
  for(let i=0;i<180;i++)dot(x+w*Math.sin(i*.035),y+h*Math.cos(i*.035),c,a)
}
function leaf(c){
  oval(20,21,18,12,ink);oval(20,20,16,10,c)
  line(1,28,37,15,cream,2)
  for(let i=10;i<31;i+=7)line(i,24-(i-10)*.36,i+3,14,cream)
}
frame('Spark')
for(let y=1;y<43;y++)for(let x=1;x<39;x++){
 const d=Math.sqrt(Math.abs(x-20)/18)+Math.sqrt(Math.abs(y-22)/20)
 if(d<1.24)dot(x,y,d<.9?cream:gold)
}
frame('Note')
box(12,6,3,28,ink);box(31,4,3,23,ink);line(13,7,30,3,ink,4)
oval(8,34,7,5,pink);oval(27,28,7,5,gold)
frame('Bubble')
oval(20,21,17,18,'a3ebff',80);ring(20,21,17,18,'64bddd');ring(20,21,16,17,white);oval(12,11,4,3,white)
frame('Heart')
for(let y=2;y<38;y++)for(let x=1;x<39;x++){
 if((x-11)**2+(y-14)**2<90||(x-28)**2+(y-14)**2<90||(y>=14&&Math.abs(x-19.5)<(38-y)*.77))dot(x,y,y>26?'d04777':pink)
}
box(9,8,4,4,white)
frame('Zzz')
for(const [x,y,w] of [[1,26,12],[13,16,10],[22,2,14]]){
 box(x,y,w,2,white);line(x+w-2,y,x,y+w-2,white,2);box(x,y+w-2,w,2,white)
}
// Small hand-lettered Cyrillic and Latin captions, one cell each.
const glyphs={'А':'25575','В':'65656','Ж':'55755','Р':'65644','И':'55775','К':'55655','У':'55224','М':'57755','Я':'35355','Н':'55755','І':'72227','Т':'72222','!':'22202',H:'55755',I:'72227',Y:'55222',P:'65644',M:'57755',E:'74647',O:'25552',W:'55575',R:'65655',B:'65656',T:'72222',' ':'00000'}
function caption(name,t){
 frame(name)
 oval(20,19,19,16,ink);oval(20,19,18,14,cream)
 for(let i=0;i<6;i++)box(9,32+i,7-i,1,ink)
 for(let i=0;i<5;i++)box(10,30+i,5-i,1,cream)
 const w=t.length>4?1:2
 for(let i=0;i<t.length;i++)for(let y=0;y<5;y++)for(let x=0;x<3;x++)
 if(Number(glyphs[t[i]][y])&(4>>x))box(20-(t.length*4-1)*w/2+(4*i+x)*w,11+y*3,w,3,ink)
}
caption('Hi','HI!')
caption('Vit','ВІТА!')
frame('Hole')
oval(20,23,19,17,wood);oval(20,21,17,14,'592e36');oval(20,22,15,12,'271c30')
for(const x of [3,7,10,26,32])box(x,29+x%6,4,4,'de944f')
frame('Dirt');oval(18,23,14,15,wood);box(8,12,11,9,'e69e61')
frame('Leaf');leaf('ef8234')
frame('Cap')
box(13,17,14,24,ink);box(15,18,10,21,cream)
oval(20,17,18,13,ink);oval(20,17,16,11,'e84e38')
for(const x of [10,17,26])oval(x,12+x%7,3,3,cream)
frame('Basket')
ring(20,18,15,15,ink);ring(20,18,14,14,gold)
box(2,18,36,23,ink);box(4,20,32,19,wood)
for(let i=0;i<4;i++)for(let j=0;j<3;j++)box(5+i*7+j%2*3,21+j*6,5,4,'e49b4d')
frame('Tail')
oval(19,22,18,14,ink);oval(19,21,16,11,'eb712d');oval(8,20,7,9,cream)
caption('Yip','YIP!')
caption('FoxUa','РИК!')
frame('Pool')
oval(20,22,19,17,'298ec0',200);oval(20,21,17,14,blue,220)
for(let i=0;i<5;i++)line(6+i*2,22+i*3,26+i,12+i*3,[pink,gold,green,blue,'9f89fc'][i],2)
line(8,15,18,11,white,2)
frame('Drop')
oval(20,26,12,15,'268fcf');oval(20,26,10,12,blue);oval(16,21,4,5,white)
for(let i=0;i<12;i++)box(20-Math.floor(i/2),3+i,1+i,1,blue)
frame('Ripple')
ring(20,21,18,18,'a8f3ff');ring(20,21,16,16,white)
frame('Fly')
oval(11,13,9,10,cream);oval(29,13,9,10,cream);oval(20,25,11,11,ink);oval(16,22,3,3,white)
frame('Tongue');box(0,10,40,22,'ae3f6b');box(0,13,40,14,pink)
frame('Parasol')
box(19,5,3,39,ink);oval(20,18,19,15,ink);oval(20,18,17,13,'ffd74e')
oval(20,20,9,15,'ffa338')
for(let i=0;i<3;i++)oval(8+i*12,29,6,6,'e37236')
frame('Throat')
oval(20,21,18,19,'699746');oval(20,21,16,17,'c6f58a');oval(14,15,5,4,cream)
frame('Pad');leaf('55ba52')
frame('Oar');box(18,1,4,40,wood);oval(20,34,8,8,green)
frame('Rainbow')
for(let band=0;band<6;band++)for(let a=0;a<3.15;a+=.025){
 box(19+(18-band*2)*Math.cos(a),40-(36-band*3)*Math.sin(a),2,3,[pink,'ff915e',gold,green,blue,'b496ff'][band])
}
caption('Ribbit','RIB!')
caption('Kva','КВА!')
frame('Petal')
oval(19,22,13,19,'e959a5');oval(20,20,11,17,'ffb5d4')
line(17,9,21,30,cream,2)
frame('Paw')
oval(20,25,16,15,cream);oval(20,26,10,8,pink)
for(let x=6;x<36;x+=10){oval(x,12,5,7,cream);oval(x,12,3,4,pink)}
frame('Icon')
box(2,2,36,39,'6860b2',194);box(5,5,30,33,'adbbff',205)
oval(20,20,11,12,cream);oval(20,20,7,8,blue)
frame('Sun')
for(let y=0;y<44;y++)for(let x=0;x<40;x++){
 const r=Math.hypot((x-20)/20,(y-22)/22)
 if(r<1)dot(x,y,'ffe270',Math.floor(189*(1-r*r)**2))
}
frame('Laser');oval(20,22,17,18,'ff1139',141);oval(20,22,12,12,'ff0036');oval(20,22,5,6,white)
frame('Carton')
box(3,5,34,37,ink);box(5,6,30,34,'cc8245');box(2,5,36,9,'efa856')
box(16,6,7,13,cream);box(23,29,9,7,'ffc680');box(25,31,5,2,wood)
frame('Moon')
oval(20,21,18,19,cream);oval(11,23,4,4,'efcca3');oval(25,32,5,4,'efcca3')
frame('Kitten')
oval(20,30,13,13,ink);oval(19,17,15,11,ink)
for(let i=0;i<11;i++){box(6,1+i,1+i,2,ink);box(33-i,1+i,1+i,2,ink)}
box(11,16,4,5,gold);box(24,16,4,5,gold)
caption('Meow','MEOW')
caption('Miau','МЯУ!')
// Each actor uses the same eight-frame layout as the original trio.
function actor(name,paint){
 const data=Buffer.alloc(40*44*4*8)
 for(let f=0;f<8;f++){
  buf=Buffer.alloc(40*44*4)
  const lift=[0,-1,-2,-1,-4,-1,1,-2][f]
  paint(f,lift)
  for(let y=0;y<44;y++)buf.copy(data,(y*8+f)*160,y*160,y*160+160)
 }
 writeFileSync(new URL('../'+name+'_atlas.bin',root),data)
}
function eye(x,y,f){
 if(f===6){line(x-2,y,x+2,y,ink,2);return}
 oval(x,y,2,3,ink);dot(x,y-1,white)
}
function feet(f,h,c){
 const d=[2,0,-2,0,3,-2,0,1][f]
 oval(14-d,39+h,5,2,c);oval(26+d,39+h,5,2,c)
}
actor('penguin',(f,h)=>{
 feet(f,h,'ffab35')
 oval(20,25+h,13,15,'162c51');oval(19,15+h,13,12,'162c51')
 oval(21,27+h,10,12,'d4efff')
 for(let x of [16,25]){oval(x,16+h,6,8,white);eye(x,15+h,f)}
 box(17,19+h,8,3,gold);box(19,22+h,4,1,'f89730')
 oval(8,28+h,4,6+h,'234378');box(7,23+h,26,4,'ef4358');box(7,25+h,26,1,'ff806b')
 box(12,5+h,17,3,'75e2fd');oval(20,5+h,7,3,'38b1ec');dot(24,16+h,white)
})
frame('Ice');box(2,7,36,32,'64bce4');box(2,4,36,27,'dcfaff');line(6,23,19,9,white,3)
frame('Fish');oval(15,22,14,11,blue);oval(33,22,6,14,'62e5ca');eye(8,20,0);line(10,27,21,27,cream,2)
frame('Snow');oval(20,22,19,19,'aeecff');oval(20,19,18,16,white)
frame('Gull');line(1,7,19,23,white,4);line(19,23,35,6,white,4);oval(20,25,11,6,cream);box(30,22,8,3,gold)
frame('Scarf');box(0,8,40,28,'ef4358');box(6,8,6,28,cream);box(17,8,4,28,gold)
actor('hedgehog',(f,h)=>{
 feet(f,h,wood)
 for(let j=0;j<12;j++){let a=j*.29;line(17,23+h,15-15*Math.cos(a),23+h-18*Math.sin(a),j%2?'603846':'854237',4)}
 oval(17,25+h,15,14,'834139')
 for(let j=0;j<5;j++)line(4+j*4,17+h+j%2*4,7+j*4,20+h+j%2*4,'e48a50',2)
 oval(24,28+h,11,10,'ffcf87');oval(29,30+h,9,5,cream);oval(36,28+h,3,3,ink)
 oval(18,19+h,4,4,'de9759');eye(26,25+h,f);box(20,30+h,4,2,pink)
})
frame('Apple');oval(13,25,11,15,'e63438');oval(25,24,12,16,'ff5946');line(19,13,22,1,wood,3);oval(27,6,6,3,green);box(9,15,5,5,cream)
frame('Nut');oval(20,22,18,17,'853d21');oval(20,31,14,7,'e9b46b');oval(12,13,5,3,'f39558')
frame('Shade');oval(20,23,19,17,ink,120)
frame('Quills');for(let j=0;j<12;j++){let a=j*Math.PI/6;line(19,21,18+17*Math.cos(a),20+18*Math.sin(a),wood,3)}
actor('bee',(f,h)=>{
 for(let j=0;j<2;j++){let x=12+j*10;oval(x,13+h,7,9+h,'83afdc');oval(x,13+h,5,7+h,'eaffff')}
 oval(17,27+h,15,11,ink);oval(17,27+h,13,9,gold)
 for(let x of [9,16])box(x,19+h,4,17,ink)
 oval(27,25+h,10,10,'ffb733');eye(31,24+h,f);box(25,27+h,4,2,pink)
 line(32,16+h,36,11+h,ink,2);oval(36,11+h,2,2,ink)
 for(let x of [15,25])line(x,35+h,x+h,39,ink,2)
})
frame('Daisy')
for(let j=0;j<8;j++)oval(20+13*Math.cos(j*.785),22+13*Math.sin(j*.785),5,7,white)
oval(20,22,8,8,gold)
frame('Hive')
for(let j=0;j<5;j++)oval(20,7+j*7,10+7*Math.sin(j*.76),6,j%2?'eb942c':gold)
oval(21,29,6,7,ink)
frame('Arrow');line(2,20,34,20,gold,4);line(20,6,34,20,gold,4);line(20,34,34,20,gold,4)
frame('Glass');box(2,1,36,42,'7ecaff',75);line(5,22,19,6,white,2);line(13,25,26,10,white,2)
actor('chameleon',(f,h)=>{
 const c=['7fd250','dd5861','f2af39','4ccdb9','6389d6','b779d6','dedbc9','645c6b'][f]
 feet(f,h,c)
 oval(18,28+h,13,9,ink);oval(18,28+h,12,8,c)
 for(let j=0;j<3;j++)line(10+5*j,22+h,14+5*j,29+h,cream,2)
 oval(28,21+h,11,12,c)
 for(let j=0;j<2;j++){let x=22+11*j;oval(x,16+h,6,7,ink);oval(x,16+h,5,6,cream);eye(x+(j?1:-1)*Math.round(2*Math.sin(f)),16+h,f)}
 line(28,26+h,35,25+h,ink)
 ring(7,31+h,6,7,c);ring(7,31+h,4,5,c);oval(7,31+h,2,2,c)
})
frame('Butterfly');for(let x of [10,30]){oval(x,13,9,11,pink);oval(x,29,8,9,'ad7de5');oval(x,11,4,4,cream)}box(18,8,4,28,ink)
frame('Specs');box(1,11,38,5,ink);for(let x of [10,30]){oval(x,23,9,12,ink);line(x-6,23,x,16,blue,2)}
frame('Cone');for(let i=0;i<24;i++)box(8+i/2,20+i,24-i,1,gold);oval(20,14,16,13,pink)
frame('Mat');box(1,4,38,36,cream);for(let x=3;x<39;x+=7)box(x,4,4,36,'ef6452')
frame('Lamp');oval(20,17,17,16,'ffe389');box(13,30,14,12,wood);line(14,15,20,27,white,2);line(20,27,26,15,white,2)
actor('ghost',(f,h)=>{
 oval(20,19+h,15,16,'b4a1ed');box(5,19+h,30,15,'b4a1ed')
 for(let j=0;j<3;j++)oval(10+j*10,33+h+(j+f)%3,5,5,'b4a1ed')
 oval(20,19+h,13,14,'f0f3ff');box(7,19+h,26,13,'f0f3ff')
 for(let j=0;j<3;j++)oval(11+j*9,31+h+(j+f)%3,4,5,'f0f3ff')
 eye(16,18+h,f);eye(26,18+h,f);oval(21,24+h,2,1+f%3,ink)
 box(10,22+h,4,2,pink);box(28,22+h,4,2,pink)
})
frame('Eyes');for(let x of [10,30]){oval(x,20,7,10,white);eye(x,20,1)}
frame('Lantern');box(18,1,5,13,green)
for(let x of [10,30,20])oval(x,24,9,16,x===20?'ff9c1b':'ea6929')
for(let x of [10,25])box(x,18,6,6,cream)
line(11,29,18,33,ink,2);line(18,33,29,28,ink,2)
frame('Candy');box(1,11,38,22,pink);oval(20,22,12,16,cream);line(11,21,21,8,pink,3);line(16,34,30,16,pink,3)
frame('Bat');for(let x of [9,31])oval(x,17,9,10,'7739ab');oval(20,24,9,12,ink);box(15,18,3,4,gold);box(23,18,3,4,gold)
frame('Book');box(2,7,36,32,'8736aa');box(4,4,32,31,cream);line(19,5,19,33,wood,2)
for(let y of [10,17,24]){box(6,y,10,2,wood);box(23,y,10,2,wood)}
frame('Page');box(4,1,31,41,cream);for(let y of [8,17,26])box(9,y,22,2,wood)
// Character props
const sheet = Buffer.alloc(40*44*4*frames.size)
let n=0
for(const f of frames.values()){
 for(let y=0;y<44;y++)f.copy(sheet,(y*frames.size+n)*160,y*160,y*160+160)
 n++
}
writeFileSync(new URL('props.bin',root),sheet)
writeFileSync(new URL('props.rs',root),'// Generated by packaging/export_season_scenes.mjs\n#[derive(Clone, Copy, Debug)]\n#[repr(u32)]\npub enum Prop {\n    '+[...frames.keys()].join(',\n    ')+',\n}\npub const COUNT: u32 = '+frames.size+';\npub const RGBA: &[u8] = include_bytes!("props.bin");\nconst _: () = assert!(RGBA.len() == COUNT as usize * 40 * 44 * 4);\n')
