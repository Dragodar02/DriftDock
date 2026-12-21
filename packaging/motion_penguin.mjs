import {actor,px,box,line,oval,eye,ink,milk,white,pink,gold,ice} from './export_polished.mjs'
// Reach, head bob, rhythm and blink for each action in catalogue order.
actor('penguin',["ЛІД!","РИБКА!","ТУП ТУП","БРР!","СНІГ!","ICE!","FISH!","TAP TAP","BRR!","SNOW!"],
 [[3,2,1,0],[1,1,2,2],[3,3,1,0],[2,1,2,0],[2,3,1,0],[3,2,3,0],[2,2,2,0],[2,3,1,2],[1,1,3,2],[2,2,1,0],[1,1,1,1]],
 ({a,f,h,paw,lag,stride,action,shut,tilt})=>{
 const navy='1e3155',blue='325582',red='d7304d',y=18+h
 for(let d of [-1,1]){oval(20+d*(6+paw),38,5,3,'d96128');oval(20+d*(6+paw),37,5,2,gold)}
 oval(20,y+10,13,12,navy);oval(21,y+11,10,10,milk)
 for(let d of [-1,1]){
  line(20+d*10,y+6,20+d*15,y+12+d*paw,navy,3);px(21+d*14,y+11+d*paw,blue)
 }
 oval(20,y,13,12,navy)
 for(let d of [-1,1]){oval(20+d*5,y+1,6,8,white);eye(20+d*5,y+1,shut);box(19+d*8,y+4,3,1,pink)}
 box(17,y+4,7,2,gold);box(19,y+6,3,1,'df6a26')
 for(let j=0;j<13;j++)box(15-j,y+10+Math.sin(a-j*.3)*2,2,4,j%5===0?gold:red)
 box(10,y+8,21,4,red);box(11,y+9,19,1,'ff7966')
 oval(19,y-9,10,6,blue);box(8,y-9,23,4,'47b8eb')
 for(let j=0;j<6;j++)box(10+j*3,y-8,1,2,ice)
 oval(19+tilt,y-15,3,3,white)
})
