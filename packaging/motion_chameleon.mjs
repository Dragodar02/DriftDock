import {actor,px,box,line,oval,eye,ink,milk,white,pink,gold,ice} from './export_polished.mjs'
// Reach, head bob, rhythm and blink for each action in catalogue order.
actor('chameleon',["ТИХО!","ЛОВЛЮ!","ХОП!","ЛАМПА","ЗНИК!","HUSH!","GOT IT","HOP!","LIGHT","HIDDEN"],
 [[1,1,1,0],[2,3,2,0],[2,1,1,0],[1,2,1,0],[3,2,2,0],[1,1,1,2],[2,2,1,0],[3,2,3,0],[3,2,1,0],[2,3,3,2],[1,1,1,1]],
 ({a,f,h,paw,lag,stride,action,shut,tilt})=>{
 const y=26+h,green='71d656',deep='307459'
 for(let d of [-1,1]){line(20+d*6,y+4,21+d*(6+paw),38,deep,3);oval(21+d*(6+paw),39,4,1,'cff470')}
 oval(19,y+1,12,9,deep);oval(20,y,12,8,green)
 for(let i=0;i<4;i++){let x=9+i*4;line(x,y-5,x+4,y+2,'caf471',2);px(x,y-6,white)}
 for(let j=0;j<56;j++){let t=j*.19+lag*.21,r=7-j*.11;oval(8+Math.cos(t)*r,y+5+Math.sin(t)*r,1,1,green)}
 oval(27,y-4,10,9,green);box(25,y+1,11,3,'d7f694')
 for(let d of [-1,1]){
  const x=27+d*6,z=y-10+Math.round(d*lag)
  oval(x,z,6,7,deep);oval(x,z,5,6,'ccec7c');oval(x,z,4,5,milk)
  eye(x+d*Math.round(2*stride),z+Math.round(lag),shut)
 }
 line(28,y+1,36,y,ink);oval(24,y+1,2,1,pink)
})
