import {actor,px,box,line,oval,eye,ink,milk,white,pink,gold,ice} from './export_polished.mjs'
// Reach, head bob, rhythm and blink for each action in catalogue order.
actor('bee',["БЗЗ!","МЕД!","В РИТМ!","СОН","КВІТКА","BUZZ!","HONEY!","DANCE!","NAP","FLOWER"],
 [[2,2,1,0],[3,3,2,0],[2,3,1,2],[2,1,2,0],[3,3,3,0],[1,1,1,1],[3,2,2,0],[1,1,2,2],[3,2,3,0],[1,2,2,2],[3,3,1,0]],
 ({a,f,h,paw,lag,stride,action,shut,tilt})=>{
 const y=25+h,amber='eb8327'
 for(let i=0;i<2;i++){
  const x=10+i*10,w=5+i,dy=6+Math.round(4*Math.sin(a*3+i))
  oval(x,y-7-dy,w+1,dy+2,'649bbe');oval(x,y-7-dy,w,dy+1,ice)
  line(x,y-6,x-3,y-9-2*dy,white);px(x+2,y-9-dy,white)
 }
 for(let d of [-1,1])line(17+d*5,y+5,18+d*(5+paw),y+11,ink,2)
 line(2,y+2,9,y,ink,2);oval(16,y,13,10,amber);oval(15,y-1,12,8,gold)
 for(let x of [8,15])for(let n=-8;n<=8;n++)box(x-Math.cos(n*.18)*2,y+n,4,1,n>4?ink:'583236')
 oval(27,y-2,10,10,amber);oval(27,y-3,9,9,'ffdc55')
 for(let d of [-1,1]){
  line(27+d*4,y-10,27+d*(6+tilt),y-16,ink);oval(27+d*(6+tilt),y-16,1,1,gold)
  eye(28+d*4,y-3,shut);box(27+d*6,y,3,2,pink)
 }
 box(27,y+1,3,1,ink);oval(23,y+7-paw,2,2,ink)
})
