#!/usr/bin/env python3
# Per-run table of a warm-up session directory. Usage: python3 -I rows.py DIR PREFIX
# DIR holds <PREFIX>driver.log, <PREFIX>sample.txt and <PREFIX>run-*.log.
import re, statistics as st, sys, glob, os, math
d, pre = sys.argv[1], sys.argv[2]
state = {}
for l in open(os.path.join(d, pre + "driver.log")):
    m = re.match(r"(run-\w+|bench-\w+) (before|after)", l)
    if m:
        state[(m[1], m[2])] = dict(re.findall(r"(\w+)=(\S+)", l))
samples = [(float(a[0]), int(a[1]), int(a[2]) / 1000, a[4]) for a in
           (l.split() for l in open(os.path.join(d, pre + "sample.txt"))) if len(a) == 5]
med = st.median
for f in sorted(glob.glob(os.path.join(d, pre + "run-*.log"))):
    name = os.path.basename(f)[len(pre):-4]
    text = open(f).read()
    if "VERDICT rotate PASS" not in text:
        print(name, "INCOMPLETE, not tabulated"); continue
    blend = {int(m[1]): int(m[2]) for m in re.finditer(r"^compose .*?submission=(\d+).*?blend_us=(\d+)", text, re.M)}
    ft = {}
    for l in text.splitlines():
        if l.startswith("frame_times "):
            kv = dict(re.findall(r"(\w+)=(\S+)", l))
            ft[int(kv["submission"])] = kv
    v = [blend[i] for i in range(2, 301)]
    seq = [int(ft[i]["flip_sequence"]) - int(ft[i-1]["flip_sequence"]) for i in range(2, 301)]
    c2f = [(int(ft[i]["flip_ns"]) - int(ft[i]["commit_start_ns"])) // 1000 for i in range(2, 301)]
    t0, t1 = int(ft[1]["commit_start_ns"]) / 1e9, int(ft[300]["flip_ns"]) / 1e9
    s = [x for x in samples if t0 <= x[0] <= t1]
    # step search: medians of 15 frames before and after each submission
    jump, at = max((abs(med(v[i:i+15]) - med(v[i-15:i])), i + 2) for i in range(15, len(v) - 14))
    win = [med(v[i:i+25]) for i in range(0, len(v) - 24)]
    b, a = state[(name, "before")], state[(name, "after")]
    q = sorted(v)
    print("|", " | ".join(str(x) for x in (
        name, b["date"][11:19], int(b["temp"]) // 1000, int(a["temp"]) // 1000,
        "%g to %g" % (min(x[2] for x in s), max(x[2] for x in s)),
        "%g" % med(v), q[math.ceil(.95 * len(q)) - 1], q[0], q[-1], "%g" % med(c2f),
        ",".join("%d:%d" % (k, seq.count(k)) for k in sorted(set(seq))),
        "%g to %g" % (min(win), max(win)), "%g @ %d" % (jump, at))), "|")
    clk = {x[1] for x in s}
    tr = int(a["total_trans"]) - int(b["total_trans"])
    print("#CHK", name, len(s), clk, {x[3] for x in s}, tr, b["freq"], a["freq"], b["fan_duty_ns"], a["fan_duty_ns"], "t0-uptime", round(t0 - float(b["uptime"]), 2))
