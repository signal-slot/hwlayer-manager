#!/usr/bin/env python3
# Builds the per-frame table of the page from driver-accept-all/*.out and */run.out.
import re,sys
D=sys.argv[1]
V=[("plain","plain","plain"),("comp-linear","comp-linear-modeset","comp-linear"),("comp-afbc","comp-afbc-modeset","comp-afbc"),("comp-afbc41","comp-afbc41-modeset","comp-afbc41")]
def res(v):
    r=[]
    for l in open(f"{D}/driver-accept-all/{v}.out"):
        if l.startswith("result "):
            d=dict(re.findall(r"(\w+)=(\S+)",l.split(" origin=")[0])); r.append(d)
    return r
def cls(runv):
    out={}
    for m in ("structural","full"):
        for l in open(f"{D}/{runv}/run.out"):
            if l.startswith("[") and f"model={m} " in l:
                f=re.search(r"frame=(\S+) class=(\S+)",l); out[(m,f[1])]=f[2]
    return out
R={n:res(d) for n,_,d in V}; C={n:cls(r) for n,r,_ in V}
names=[d["frame"] for d in R["plain"]]
def cell(n,i):
    d=R[n][i]
    return f'{d["placed"]}/{d["layers"]}, {d["planes"]}, comp={d.get("comp","n/a")}'
print("| # | frame | plain | comp linear | comp AFBC 0x...22 | comp AFBC 0x...41 | run class (structural/full), plain -> AFBC 22 |")
print("|---|---|---|---|---|---|---|")
for i,f in enumerate(names):
    cs=lambda n:f'{C[n][("structural",f)]}/{C[n][("full",f)]}'
    a,b=cs("plain"),cs("comp-afbc")
    print(f"| {i+1} | {f} | "+" | ".join(cell(n,i) for n,_,_ in V)+f" | {a if a==b else a+' -> '+b} |")
