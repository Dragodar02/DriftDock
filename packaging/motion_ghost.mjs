import {actor,px,box,line,oval,eye,ink,milk,white,pink,gold,ice} from './export_polished.mjs'
// Reach, head bob, rhythm and blink for each action in catalogue order.
actor('ghost',["БУУ!","А ДЕ Я?","ТАНОК","СОН","МАГІЯ!","BOO!","HIDE!","DANCE!","NAP","MAGIC!"],
 [[2,1,1,0],[3,2,2,0],[2,3,2,0],[1,1,1,2],[2,2,3,0],[2,1,1,0],[2,1,2,2],[3,2,3,0],[3,3,2,0],[1,1,1,0],[1,1,1,1]],
 ({a,f,h,paw,lag,stride,action,shut,tilt})=>{
 const y=20+h,edge='9575cd',pale='eeeaff'
 oval(20,y,14,15,edge);oval(20,y-1,13,14,pale)
 for(let x=6;x<35;x++){
  const length=15+Math.round(3*Math.sin(a+x*.6))
  box(x,y,1,length,edge);if(x>6&&x<34)box(x,y,1,length-3,pale)
 }
 for(let d of [-1,1]){
  oval(20+14*d,y+5+paw*d,3,4,edge);oval(20+14*d,y+4+paw*d,2,3,white)
  eye(20+d*6,y-1,shut);oval(20+9*d,y+3,2,1,pink)
 }
 oval(20,y+4,2,action===2?3:1,ink);px(20,y+5,pink)
 oval(13,y-9,3,2,white);box(10,y+9,21,2,'754aa7');oval(20,y+11,3,3,gold);px(20,y+10,white)
 for(let j=0;j<3;j++)px(11+j*7,y+13+tilt,'b695ef')
})
