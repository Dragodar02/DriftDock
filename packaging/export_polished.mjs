// Original indexed pixel drawings. 12 walking frames, 11 strips of 10 action
// frames and five captions in each language. No fonts or external artwork.
import { writeFileSync } from 'node:fs'
const root=new URL('../apps/fx/src/seasonal_mascot/',import.meta.url)
const ink='302438',milk='fff3d4',white='ffffff',pink='fc8490',gold='ffbe45',ice='7be3f7'
let tile
function px(x,y,c){
 x=Math.round(x);y=Math.round(y)
 if(x>=0&&y>=0&&x<40&&y<44)tile[y*40+x]=c
}
function box(x,y,w,h,c){for(let j=0;j<h;j++)for(let i=0;i<w;i++)px(x+i,y+j,c)}
function oval(x,y,w,h,c){
 for(let j=-Math.floor(h);j<=h;j++)for(let i=-Math.floor(w);i<=w;i++)
 if((i/w)**2+(j/h)**2<=1)px(x+i,y+j,c)
}
function line(x,y,a,b,c,r=1){
 const n=Math.max(Math.abs(a-x),Math.abs(b-y),1)
 for(let i=0;i<=n;i++)box(x+(a-x)*i/n,y+(b-y)*i/n,r,r,c)
}
function eye(x,y,closed,look=0){
 if(closed){box(x-2,y,5,1,ink);px(x-2,y-1,ink);px(x+2,y-1,ink);return}
 oval(x,y,2,3,ink);box(x-1+look,y-2,2,2,white);px(x+1,y+1,'9ecbd7')
}
const glyph={A:'25755',B:'65656',C:'34443',D:'65556',E:'74647',F:'74644',G:'34553',H:'55755',I:'72227',J:'11152',K:'55655',L:'44447',M:'57755',N:'57775',O:'25552',P:'65644',Q:'25573',R:'65655',S:'34216',T:'72222',U:'55557',V:'55552',W:'55775',X:'55255',Y:'55222',Z:'71247','!':'22202','?':'61202',' ':'00000','У':'55224','И':'55775','Б':'74656','Г':'74444','Л':'35555','Д':'35575','З':'61216','Ч':'55711','Ш':'55557','Я':'35355','Ж':'55755','Є':'34643','Ю':'55755','Ц':'55573','Ь':'44656','П':'75555','Й':'25775','Ф':'27772','Щ':'55573','Ї':'52227'}
for(const [a,b] of Object.entries({А:'A',В:'B',С:'C',Е:'E',Н:'H',І:'I',К:'K',М:'M',О:'O',Р:'P',Т:'T',Х:'X'}))glyph[a]=glyph[b]
function caption(s){
 if(s.length>8)throw Error(s)
 box(3,8,34,25,white);box(1,11,38,19,white)
 for(let i=0;i<5;i++)box(9,33+i,7-i,1,white)
 for(let i=0;i<s.length;i++)for(let y=0;y<5;y++)for(let x=0;x<3;x++)
 if(Number(glyph[s[i]][y])&(4>>x))box(20-s.length*2+i*4+x,13+y*3,1,3,ink)
}
function actor(name,lines,poses,draw){
 const count=132,data=Buffer.alloc(count*40*44*4)
 if(lines.length!==10||poses.length!==11)throw Error(name)
 for(let n=0;n<count;n++){
  tile=Array(40*44).fill(null)
  if(n>=122)caption(lines[n-122])
  else{
   const action=n<12?-1:Math.floor((n-12)/10)
   const f=n<12?n:(n-12)%10,t=f/(n<12?12:10),a=t*Math.PI*2
   const [reach,nod,tempo,blink]=action<0?[1,1,1,0]:poses[action]
   const stride=Math.sin(a*tempo),lag=Math.sin(a*tempo-0.8)
   const anticipation=[0,1,2,0,-2,-3,-2,-1,1,0][f]||0
   const h=Math.round(action<0?-2*Math.abs(stride):anticipation*nod)
   const paw=Math.round(stride*reach)
   draw({a,f,h,paw,lag,stride,action,shut:blink===1||(blink===2&&f>=4&&f<8)||f===9,tilt:Math.round(lag*2)})
  }
  for(let y=0;y<44;y++)for(let x=0;x<40;x++){
    let j=y*40+x,c=tile[j]
    if(!c&&((x&&tile[j-1])||(x<39&&tile[j+1])||tile[j-40]||tile[j+40]))c=ink
    if(!c)continue
    let at=(y*40*count+n*40+x)*4
    data.writeUIntBE(parseInt(c,16),at,3);data[at+3]=255
  }
 }
 writeFileSync(new URL(name+'_motion.bin',root),data)
}
export {actor,px,box,line,oval,eye,ink,milk,white,pink,gold,ice}
