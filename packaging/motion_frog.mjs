import {actor,px,box,line,oval,eye,ink,milk,white,pink,gold,ice} from './export_polished.mjs'
// Reach, head bob, rhythm and blink for each action in catalogue order.
actor('frog',["КВА!","ПЛЮСЬ!","ХОР!","ТИША","ВЕСЕЛКА","RIBBIT","SPLASH","SING!","QUIET","RAINBOW"],
 [[2,1,1,0],[1,1,1,2],[3,3,1,0],[1,1,2,1],[3,2,3,0],[3,3,2,0],[1,2,1,0],[2,2,2,0],[2,1,3,2],[2,1,1,0],[3,2,1,0]],
 ({a,f,h,paw,lag,stride,action,shut,tilt})=>{
 const green='73d541',mint='cbef78',deep='24775b'
 const y=24+h,can=9+tilt
 line(8,can,9,y+10,'9b5836',2)
 for(let n=-16;n<=16;n++){
  let b=Math.sqrt(1-n*n/260)
  box(19+n,can+2-8*b,1,1+8*b,Math.abs(n)<6?'ffca43':n<0?'ff8541':'f56343')
 }
 for(let x of [7,15,23,31])oval(x,can+2,4,2,x===15?gold:'ed5a37')
 for(let d of [-1,1]){
  oval(20+d*10,34+h/2,6,5,deep)
  oval(20+d*(10+paw),39,6,2,gold)
 }
 oval(20,31+h,10,8,green);oval(20,32+h,7,5+Math.round(stride),mint)
 oval(20,y,14,7,deep);oval(20,y-1,14,6,green)
 for(let d of [-1,1]){
  let x=20+8*d;oval(x,y-5,6,6,green);oval(x,y-5,4,4,milk);eye(x,y-5,shut)
  box(x-1,y+1,3,2,pink);oval(20+d*8,33+h+d*paw,3,3,green)
 }
 line(16,y+2,24,y+2,ink);px(15,y+1,ink);px(25,y+1,ink)
 if(action===8)oval(20,y+2,3,1+Math.abs(paw),pink)
 box(18,y-5,2,1,mint)
})
