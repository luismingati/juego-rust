const P=require('../plantas-logica.js');
let s=7;const rnd=()=>{s=(s*1664525+1013904223)%4294967296;return s/4294967296};
const pick=a=>a[Math.floor(rnd()*a.length)];
const OFF={...P.RULES,on:false};
const deck=[['quartel',20],['lancaria',20],['arquearia',20],['torre',20],['forja',20],['muralha',20],['monasterio',12],['alojamento',12],['oficina',12],['mercado',3],['arsenal',3]];
const draw=(have)=>{const w=deck.map(([id,v])=>[id,v*(have.has(id)&&P.PIECES[id].build?2:1)]);let t=w.reduce((a,x)=>a+x[1],0)*rnd();for(const[id,v]of w){t-=v;if(t<0)return id}return'quartel'};
const lots=b=>{const o=[];for(let y=0;y<b.h;y++)for(let x=0;x<b.w;x++)o.push(P.key(x,y));return o};
function climb(b,r,n=30){ // reposiciona
  let best=null;const L=lots(b),bag=Object.values(b.lots);
  for(let t=0;t<n;t++){let a=[...bag,...Array(L.length-bag.length).fill(null)];if(t||1)for(let i=a.length-1;i>0;i--){const j=Math.floor(rnd()*(i+1));[a[i],a[j]]=[a[j],a[i]]}
    const mk=a=>({w:b.w,h:b.h,lots:Object.fromEntries(a.map((p,i)=>[L[i],p]).filter(e=>e[1]))});
    let f=P.read(mk(a),r).force,go=true;while(go){go=false;for(let i=0;i<a.length;i++)for(let j=i+1;j<a.length;j++){[a[i],a[j]]=[a[j],a[i]];const g=P.read(mk(a),r).force;if(g>f+1e-6){f=g;go=true}else[a[i],a[j]]=[a[j],a[i]]}}
    if(!best||f>best.f)best={f,b:mk(a)}}return best}
const sizes={1:[3,3],5:[4,3],8:[4,4],12:[5,4]};
function run(r){ // compra 1-2 cartas por dia, a melhor na hora
  let b={w:3,h:3,lots:{'1,1':{id:'quartel',level:1}}};const snap={};
  for(let d=1;d<=15;d++){if(sizes[d])[b.w,b.h]=sizes[d];
    const have=()=>new Set(Object.values(b.lots).map(p=>p.id));let hand=[0,1,2].map(()=>draw(have()));
    for(let k=0;k<2;k++){let best=null;const base=P.read(b,r).force;
      for(const id of new Set(hand))for(const l of lots(b)){const c=b.lots[l];let q;if(!c)q={id,level:1};else if(c.id===id&&P.PIECES[id].build&&c.level<3)q={id,level:c.level+1};else continue;
        const nb={...b,lots:{...b.lots,[l]:q}};const v=P.read(nb,r).force-base+rnd()*1e-6;if(v>1&&(!best||v>best.v))best={v,nb,id}}
      if(best){b=best.nb;hand.splice(hand.indexOf(best.id),1)}}
    if([5,10,15].includes(d))snap[d]=b}
  return snap}

for(const [w,h,n] of [[[3,3,7],[4,4,13],[5,5,21]][+process.argv[2]]])for(const stack of [process.argv[3]]){let same=0,g=0,lost=0,k={},M=+process.argv[4];
  for(let i=0;i<M;i++){const b={w,h,lots:{}};const L=lots(b);for(let j=0;j<n;j++)b.lots[L[j]]={id:draw(new Set()),level:w>3?pick([1,2,3]):1};
    const R=stack==='dobro'?{...P.RULES,fileira:.4,praca:.4}:P.RULES;const a=climb(b,OFF,12),c=climb(b,R,12);const ig=P.read(a.b,R).force;if(!ig||!c.f){M--;continue}g+=c.f/ig-1;lost+=1-P.read(c.b,OFF).force/a.f;if(ig>=c.f-1e-3)same++;for(const x of new Set(P.read(c.b,R).plants.map(p=>p.kind)))k[x]=(k[x]||0)+1}
  console.log(w+'x'+h,'soma igual',stack,'planejar vale +'+(g/M*100).toFixed(1)+'%','perde de Melhoria',(lost/M*100).toFixed(1)+'%','arrumação igual',same+'/'+M,JSON.stringify(k))}
