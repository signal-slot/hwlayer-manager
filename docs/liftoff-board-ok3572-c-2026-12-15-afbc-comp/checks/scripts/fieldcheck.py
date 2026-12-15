import sys,re,os
NOCOMP=os.environ.get("NOCOMP")=="1"
def load(p):
    d={}
    for l in open(p):
        if not l.startswith('frame '): continue
        t=l.split(); idx=int(t[1])
        kv={k:v for k,v in (x.split('=',1) for x in t if '=' in x)}
        d[idx]=(t[2],{k:v for k,v in kv.items() if not k.endswith("_ns") and not (k=="comp" and NOCOMP)})
    return d
ref=load(sys.argv[1]); new=load(sys.argv[2])
diff=[i for i in sorted(set(ref)|set(new)) if ref.get(i)!=new.get(i)]
print(f"{sys.argv[1].split('/')[-2]} -> {sys.argv[2].split('/')[-2]}: {len(ref)}/{len(new)} frames, non-timing fields differ on: {diff or 'none'}")
