import sys
def load(p):
    d={}; stab=[0,0]
    for l in open(p):
        if not l.startswith('frame '): continue
        t=l.split()
        kv=dict(x.split('=',1) for x in t if '=' in x)
        for k,v in kv.items():
            if k.endswith('_stable'): stab[1]+=1; stab[0]+= v=='1'
        d[int(t[1])]={k:v for k,v in kv.items() if not (k.endswith('_ns') or k.endswith('_stable') or k.startswith('liftoff') or k=='class')}
    return d,stab
a,_=load(sys.argv[1]); b,s=load(sys.argv[2])
print(sys.argv[2].split('/')[-2], 'rust fields differ from', sys.argv[1].split('/')[-2], 'on:', [i for i in sorted(set(a)|set(b)) if a.get(i)!=b.get(i)] or 'none', f'stable={s[0]}/{s[1]}')
