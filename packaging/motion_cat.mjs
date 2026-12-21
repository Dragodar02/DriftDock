import {actor,px,box,line,oval,eye,ink,milk,white,pink,gold,ice} from './export_polished.mjs'
// Reach, head bob, rhythm and blink for each action in catalogue order.
actor('cat',["НЯВ!","ЛАПКА","МУР!","СОН","КВІТИ!","MEOW!","PAWS!","PURR!","NAP","BLOOM!"],
 [[2,1,1,0],[1,1,2,2],[3,2,1,0],[1,1,2,1],[3,2,3,0],[3,3,1,0],[3,2,2,0],[1,1,1,1],[3,2,2,0],[1,3,1,2],[2,1,2,0]],
 ({a,f,h,paw,lag,stride,action,shut,tilt})=>{
 const fur='eef0ff',shade='ada4d6',rose='fe94bd'
 for(let i=0;i<18;i++)oval(8+4*Math.sin(i/4+lag*.7),34-i,3,3,i<12?shade:fur)
 for(let d of [-1,1]){oval(21+d*(5+paw),38,4,2,shade);oval(21+d*5,36,3,3,fur)}
 oval(21,30+h,10,8,shade);oval(22,28+h,9,8,fur)
 const y=18+h
 for(let d of [-1,1]){
  let x=22+d*10
  for(let n=0;n<11;n++){let w=n>>1;box(x-w+d*tilt*(1-n/11),y+n-14,w*2+1,1,shade)}
  line(x,y-10,x-d*2,y-5,rose,2)
 }
 oval(22,y,14,11,shade);oval(22,y-1,13,10,fur)
 for(let j=-1;j<2;j++)box(21+j*4,y-10,2,4-Math.abs(j),shade)
 for(let d of [-1,1]){
  eye(22+d*6,y,shut);oval(22+d*9,y+3,2,1,rose)
  for(let j=0;j<2;j++)line(22+d*9,y+3+j,22+d*15,y+2+j*4,'705579')
 }
 box(21,y+2,3,2,pink);px(21,y+4,ink);px(23,y+4,ink)
 for(let j=0;j<5;j++)oval(31+Math.cos(j*1.257)*3,y-9+Math.sin(j*1.257)*3,2,2,rose)
 oval(31,y-9,1,1,gold);box(15,y+10,14,2,'be4575');oval(22,y+13,2,2,gold)
 oval(29,34+h-paw,3,3,white);px(30,34+h-paw,rose)
})
