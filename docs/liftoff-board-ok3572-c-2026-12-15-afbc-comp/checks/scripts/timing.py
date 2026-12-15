import sys,statistics as st
for p in sys.argv[1:]:
    ap=[];te=[];per={}
    for l in open(p+'/liftoff.out'):
        if not l.startswith('frame'): continue
        t=l.split(); kv=dict(x.split('=',1) for x in t if '=' in x)
        if kv['verdict']!='accept': continue
        a=int(kv['apply_ns']);b=int(kv['test_ns']); ap.append(a);te.append(b); per[int(t[1])]=a
    rm=[];rp=[]
    for l in open(p+'/result.txt'):
        if not l.startswith('frame'): continue
        kv=dict(x.split('=',1) for x in l.split() if '=' in x)
        for k,v in kv.items():
            if k in('advise_median_ns','engine_median_ns') and v!='-': rm.append((k,int(v),l.split()[1]))
            if k.endswith('_p99_ns') and not k.startswith('liftoff') and v!='-': rp.append((int(v),k,l.split()[1]))
    adv=[x[1] for x in rm if x[0]=='advise_median_ns']; eng=[x[1] for x in rm if x[0]=='engine_median_ns']
    print(p, f"n={len(ap)} apply med={st.median(ap)/1e6:.3f}ms max={max(ap)/1e6:.3f} test med={st.median(te)/1e3:.1f}us max={max(te)/1e3:.1f}us",
      ' '.join(f"f{i}={per[i]/1e6:.3f}" for i in (14,15,16,24,34)),
      f"advise {min(adv)/1e3:.1f}-{max(adv)/1e3:.1f}us engine {min(eng)/1e3:.1f}-{max(eng)/1e3:.1f}us p99max {max(rp)[0]/1e3:.1f}us {max(rp)[1]} f{max(rp)[2]}")
