"""Generate a Day 9 repair: uv run --python 3.13 --with ortools python scripts/day9_repair.py data/day9/input.txt data/day9/repaired.txt"""

from ortools.sat.python import cp_model
import sys
lines=open(sys.argv[1]).read().splitlines(); h=len(lines); w=len(lines[0]); shapes={'|':5,'-':10,'F':6,'7':12,'L':3,'J':9}
model=cp_model.CpModel(); cells=[(r,c) for r in range(h) for c in range(w) if lines[r][c]!='#']; ids={p:i for i,p in enumerate(cells)}; edges={}; arcs=[]
for (r,c),i in ids.items():
 for d,(dr,dc) in enumerate([(-1,0),(0,1),(1,0),(0,-1)]):
  if (r+dr,c+dc) in ids:
   q=ids[(r+dr,c+dc)]; e=model.new_bool_var(f'e{i}_{q}'); edges[i,q]=e; arcs.append((i,q,e))
model.add_circuit(arcs)
for (r,c),i in ids.items():
 ch=lines[r][c]
 if ch in shapes:
  for d,(dr,dc) in enumerate([(-1,0),(0,1),(1,0),(0,-1)]):
   if (r+dr,c+dc) in ids:
    q=ids[(r+dr,c+dc)]; model.add(edges[i,q]+edges[q,i]==int(bool(shapes[ch]&(1<<d))))
   elif shapes[ch]&(1<<d): raise ValueError('invalid')
solver=cp_model.CpSolver(); solver.parameters.max_time_in_seconds=240; solver.parameters.num_search_workers=8
status=solver.solve(model); print(solver.status_name(status),flush=True)
if status in (cp_model.OPTIMAL,cp_model.FEASIBLE):
 masks=[0]*len(cells)
 for i,j,e in arcs:
  if solver.boolean_value(e):
   r,c=cells[i]; rr,cc=cells[j]; d=[(-1,0),(0,1),(1,0),(0,-1)].index((rr-r,cc-c)); masks[i]|=1<<d; masks[j]|=1<<((d+2)%4)
 costs={5:2,10:3,6:5,12:7,3:11,9:13}
 print(sum(costs[masks[i]]*(1+r+1000*c) for (r,c),i in ids.items()),flush=True)
 open(sys.argv[2], 'w').write('\n'.join(''.join('#' if (r,c) not in ids else {5:'|',10:'-',6:'F',12:'7',3:'L',9:'J'}[masks[ids[r,c]]] for c in range(w)) for r in range(h)))
