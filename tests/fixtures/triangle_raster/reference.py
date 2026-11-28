"""Exact-rational independent clip/coverage/interpolation reference.
No Rust output and no GPU identity claim. Exact outer-edge ties are marked.
"""
from pathlib import Path
from fractions import Fraction as F
import argparse,hashlib,json,random
HERE=Path(__file__).resolve().parent

def distance(v,p):
 x,y,z,w=v[:4];return [x+w,w-x,y+w,w-y,z,w-z][p]
def clip(vertices):
 for p in range(6):
  if not vertices:return []
  result=[];prev=vertices[-1];dp=distance(prev,p)
  for cur in vertices:
   dc=distance(cur,p)
   if (dp>=0)!=(dc>=0):
    t=dp/(dp-dc);result.append(tuple(a+(b-a)*t for a,b in zip(prev,cur)))
   if dc>=0:result.append(cur)
   prev=cur;dp=dc
  vertices=result
 return vertices

def area(a,b,c):return(b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0])
def screen(v,extent):return((v[0]/v[3]+1)*extent[0]/2,(1-v[1]/v[3])*extent[1]/2)
def inclusive(a,b,rule):
 dx=b[0]-a[0];dy=b[1]-a[1];return dy<0 or(dy==0 and(dx>0 if rule==0 else dx<0))

def render(vertices,extent,cull,rule,rect):
 polygon=clip(vertices)
 if len(polygon)<3:return {},set()
 assert all(v[3]>0 for v in polygon)
 points=[screen(v,extent)for v in polygon];signed=next((area(points[0],points[i],points[i+1])for i in range(1,len(points)-1)if area(points[0],points[i],points[i+1])!=0),0)
 if signed==0:return {},set()
 front=signed<0
 if cull==3 or(cull==1 and front)or(cull==2 and not front):return {},set()
 if signed<0:polygon.reverse();points.reverse()
 out={};ties=set()
 for y in range(extent[1]):
  for x in range(extent[0]):
   if not(rect[0]<=x<rect[2]and rect[1]<=y<rect[3]):continue
   p=(F(2*x+1,2),F(2*y+1,2));edges=[(a,b,area(a,b,p))for a,b in zip(points,points[1:]+points[:1])]
   if any(e<0 for a,b,e in edges):continue
   if any(e==0 for a,b,e in edges):ties.add(y*extent[0]+x)
   if not all(e>0 or(e==0 and inclusive(a,b,rule))for a,b,e in edges):continue
   # Independent convex-polygon test above; choose any containing fan only
   # for interpolation. Internal fan ties cannot change continuous attributes.
   for i in range(1,len(polygon)-1):
    idx=[0,i,i+1];a,b,c=[points[j]for j in idx];den=area(a,b,c)
    if den==0:continue
    weights=[area(b,c,p)/den,area(c,a,p)/den,area(a,b,p)/den]
    if min(weights)<0:continue
    tri=[polygon[j]for j in idx];q=[weights[j]/tri[j][3]for j in range(3)];total=sum(q);uv=[sum(q[j]*tri[j][4+k]for j in range(3))/total for k in range(2)];z=sum(weights[j]*tri[j][2]/tri[j][3]for j in range(3));out[y*extent[0]+x]=[int(front),float(z),float(total),*[float(v)for v in uv]];break
   else:raise AssertionError('No interpolation triangle')
 return out,ties

def main():
 ap=argparse.ArgumentParser();ap.add_argument('--write',action='store_true');args=ap.parse_args();rng=random.Random(0x1a75c);cases=[];fragments=[];uncertain=[]
 shapes=[[(F(-3,2),F(-1,2),F(1,2),F(1)),(F(1,2),F(-3,2),F(1,2),F(1)),(F(1,2),F(1,2),F(1,2),F(1))],[(F(-1,2),F(-1,2),F(-1,2),F(1)),(F(1,2),F(-1,2),F(1,2),F(1)),(F(0),F(1,2),F(3,2),F(1))]]
 for i in range(72):
  if i<2:positions=shapes[i]
  else:positions=[tuple(F(rng.randint(-6,6),4)for _ in range(3))+(F(rng.randint(1,8),4),)for j in range(3)]
  vertices=[tuple(v)+(F(j==1),F(j==2))for j,v in enumerate(positions)];extent=[16,16];cull=i%4;rule=(i//4)%2;rect=[-2,1,15,18]if i%3==0 else[0,0,16,16]
  out,ties=render(vertices,extent,cull,rule,rect);cases.append([i,*extent,cull,rule,*rect,*[float(a)for v in vertices for a in v]])
  fragments.extend([i,p,*v]for p,v in sorted(out.items()));uncertain.extend([i,p]for p in sorted(ties))
 files={'cases.tsv':cases,'fragments.tsv':fragments,'ties.tsv':uncertain}
 for name,rows in files.items():
  text='\n'.join('\t'.join(map(str,r))for r in rows)+'\n';p=HERE/name
  if args.write:assert not p.exists();p.write_text(text)
  else:assert p.read_text()==text,'Rational raster reference drift:'+name
 print(json.dumps({'cases':len(cases),'reference_fragments':len(fragments),'exact_outer_edge_ties':len(uncertain),'scope':'Exact rational polygon coverage/interpolation; target floating outer ties separately checked, not original GPU pixel precision'}))
if __name__=='__main__':main()
