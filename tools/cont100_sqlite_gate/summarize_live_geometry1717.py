from pathlib import Path
import sys
ROOT=Path(sys.argv[1]); EXTENDED=(len(sys.argv)>2 and sys.argv[2]=="carrier")
# Declaration order matches established diagnostic partition; never add to Global.
KEYS={
'b1':['Catalog/index directories','B1 class/bucket pages','B1 posting pages','B1 order/handle pages','B1 current canonical vectors','Physical handle-location directory','Physical chunk fixed layout'],
'history':['History fixed write pages','History dynamic write pages','History short timeline element buffers','History relation/effect/top structure','History retained Gamma version pages'],
'model':['Model carrier pages','Model lifecycle pages','Model field pages','Model base standard-map key/value body minimum'],
'durability':['Causal ledger maps','Durable receipt object body minimum','Durable model-delta payload owner','Durable exact typed ID roster owners','WAL vectors and prefix slots lower bound','WAL bound descriptor bodies']
}
if EXTENDED:
 KEYS["durability"] += ["Durable model delta untagged Vec arrays","Durable intent/raw-mutation vectors","Carrier mutation exact inline roster","Carrier object bodies minimum","Carrier raw row/body arrays minimum","Carrier semantic-coordinate entries minimum","Carrier exact key byte payloads minimum"]
def pair(n,mode):
 path=ROOT/str(n)/(mode+'.stdout')
 g=None
 out={}
 for row in path.read_text().splitlines():
  xs=row.split(',')
  if xs[:3]==['ALLOC_TOTAL',mode,'global']:g=int(xs[-2])
  if xs[:2]==['EXACT_OWNER',mode]:
   k=xs[2]; values=list(map(int,xs[3:]))
   assert len(values)==len(KEYS[k]),(n,mode,k,values)
   out.update(zip(KEYS[k],values))
 assert g is not None and len(out)==sum(map(len,KEYS.values())) and sum(out.values())<=g,(n,mode,sum(out.values()),g)
 out['No disjoint geometry yet (residual requested live)']=g-sum(out.values())
 out['Global live (not another group)']=g
 return out
print('| Boundary | Owner | 131072 live B | 1M live B | observed Δ live B / Δ rows |')
print('|---|---|---:|---:|---:|')
for mode in ('seed','reopen'):
 a,b=(pair(n,mode) for n in (131072,1000000))
 for k,v in sorted(b.items(),key=lambda x:-x[1]):
  print(f'| {mode} | {k} | {a[k]:,} | {v:,} | {(v-a[k])/(1000000-131072):.2f} |')
