import sys,re,shlex
a=[l for l in open(sys.argv[1]).read().splitlines()]; b=open(sys.argv[2]).read().splitlines()
ft=[l for l in a if l.startswith('frame_times ')]
bad=[i for i,l in enumerate(a) if l.startswith('frame_times ') and not a[i-1].startswith('compose ')]
a2=[l for l in a if not l.startswith('frame_times ')]
print(f"lines: with={len(a)} without={len(b)} frame_times={len(ft)} with_minus_frame_times={len(a2)}")
print(f"frame_times lines in the run without the flag: {sum(l.startswith('frame_times') for l in b)}; not directly after a compose record: {len(bad)}")
print("byte-identical lines:",sum(x==y for x,y in zip(a2,b)),"of",len(b))
diff={}; struct=0
for x,y in zip(a2,b):
    if x==y: continue
    X,Y=shlex.split(x),shlex.split(y)
    if len(X)!=len(Y) or X[0]!=Y[0]: struct+=1; print("STRUCT",x,"|",y); continue
    for p,q in zip(X,Y):
        if p!=q:
            k=p.split('=')[0] if '=' in p and p.split('=')[0]==q.split('=')[0] else f"word({p} / {q})"
            diff.setdefault(X[0],{}).setdefault(k,0); diff[X[0]][k]+=1
print("lines of different shape:",struct)
for r in diff: print(f"differing in {r}:",", ".join(f"{k} ({n})" for k,n in diff[r].items()))
