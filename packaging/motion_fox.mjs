import {actor,px,box,line,oval,eye,ink,milk,white,pink,gold,ice} from './export_polished.mjs'
// Reach, head bob, rhythm and blink for each action in catalogue order.
actor('fox',["ГАЙДА!","ЛОВЛЮ!","ТАНЕЦЬ","СПЛЮ","ХИТРА!","LET GO!","GOT IT","DANCE!","Z Z Z","FOXY!"],
 [[2,1,1,0],[1,1,1,2],[2,2,1,0],[1,1,2,1],[3,2,2,0],[2,3,2,0],[3,2,1,0],[1,2,2,2],[3,2,3,0],[2,3,1,0],[1,1,1,1]],
 ({a,f,h,paw,lag,stride,action,shut,tilt})=>{
 const rust='ae4026',fur='f67229',sun='ffa547'
 // Swing the brush from its root, with the cream tip following a beat later.
 for(let n=0;n<12;n++){
  let b=n/11,x=15-10*b,y=32-12*b+Math.sin(a-b)*4*b
  oval(x,y,4,5,n>8?milk:rust);oval(x,y-1,3,4,n>7?white:fur)
 }
 for(let d of [-1,1]){oval(20+d*(6+paw),38,4,2,'703338');oval(20+d*6,34+h/2,3,4,rust)}
 oval(20,29+h,11,9,rust);oval(20,27+h,10,9,fur);oval(23,29+h,6,8,milk)
 const y=18+h
 for(let d of [-1,1]){
  const x=22+d*9
  for(let n=0;n<10;n++){let w=Math.floor(n*.55);box(x-w+d*tilt*(1-n/10),y-14+n,2*w+1,1,n<3?ink:fur)}
  line(x,y-10,x-d*2,y-5,'993639',2)
 }
 oval(22,y,14,10,fur);oval(22,y-4,9,5,sun)
 for(let d of [-1,1]){
  oval(22+d*7,y+5,7,5,milk);eye(23+d*6,y,shut)
  box(21+d*10,y+3,3,1,pink)
 }
 oval(23,y+5,5,4,white);oval(24,y+4,2,1,ink);px(24,y+6,ink)
 if(action===4||action===6)oval(24,y+8,2,1,pink)
 oval(29+paw,31+h-paw,3,3,'733233')
 box(13,27+h,8,2,'31808b');px(20,28+h,gold)
})
