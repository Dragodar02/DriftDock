import {actor,px,box,line,oval,eye,ink,milk,white,pink,gold,ice} from './export_polished.mjs'
// Reach, head bob, rhythm and blink for each action in catalogue order.
actor('hedgehog',["ЯБЛУКО!","ОЙ!","ТУП!","СПЛЮ","ЗАПАС!","APPLE!","OUCH!","TAP!","NAP","STASH!"],
 [[2,1,2,0],[3,2,3,1],[2,3,1,2],[1,2,1,0],[2,1,1,0],[2,3,3,2],[1,1,1,0],[3,2,1,0],[2,2,1,0],[1,3,2,1],[1,1,1,1]],
 ({a,f,h,paw,lag,stride,action,shut,tilt})=>{
 const y=26+h,brown='743849',tan='e59056'
 for(let d of [-1,1])oval(19+d*(6+paw),39,4,2,brown)
 oval(17,y,14,13,brown)
 for(let j=0;j<14;j++){
  const t=2.8+j*.27,z=(action===5?3:1)*lag
  const x=17+(15+z)*Math.cos(t),v=y+(17+z)*Math.sin(t)
  line(16+10*Math.cos(t),y+10*Math.sin(t),x,v,brown,3)
  line(x,v,x-2*Math.cos(t),v-4*Math.sin(t),j%2?tan:milk,2)
 }
 for(let j=0;j<8;j++){let x=6+(j%4)*4;line(x,y-8+(j>>2)*6,x+2,y-5+(j>>2)*6,tan)}
 oval(23,y+2,11,10,tan);oval(25,y+3,10,9,'ffcc8f')
 oval(17,y-5+tilt,4,4,tan);oval(17,y-5+tilt,2,2,pink)
 oval(30,y+5,7,5,milk);eye(26,y,shut);oval(36,y+3,2,2,ink);px(36,y+2,white)
 oval(21,y+4,2,1,pink);box(19,y+10,9,2,'408078')
 if(action===1||action===9)oval(20,y,13*Math.abs(stride)+1,9,brown)
})
