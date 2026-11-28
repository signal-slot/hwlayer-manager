#!/usr/bin/env python3
"""Regenerates the synthetic fixtures next to this file.

Run: python3 -I scripts/testdata/scmi-probe-expect/make-fixtures.py
The logs are invented in the format printed by
tests/board/imx95_m7_scmi_probe/src/main.c; they are not board output.
"""
import os

CL = [(18, "VIDEOPLL1_VCO"), (19, "VIDEOPLL1"), (37, "LDBPLL_VCO"),
      (38, "LDBPLL"), (62, "CAMAPB"), (66, "MIPIPHYCFG"),
      (67, "MIPIPHYPLLBYPASS"), (68, "MIPIPHYPLLREF"), (69, "MIPITESTBYTE"),
      (75, "DISPAPB"), (76, "DISPAXI"), (77, "RESERVED77_DISPDP"),
      (78, "DISPOCRAM"), (80, "DISP1PIX"), (81, "DISP2PIX"),
      (82, "DISP3PIX")]


def build(mode):
    out = ["hwlm-imx95-m7-scmi-probe: read-only SCMI queries, Zephyr 4.5.0, "
           "imx95_evk/mimx9596/m7",
           "SCMI protocol.version id=16 name=- result=ok value=0x00020001(2.1)",
           "SCMI base.platform id=16 name=- result=ok value=vendor=NXP "
           "sub_vendor=- impl=0x0 protocols=5 agents=4",
           "SCMI base.agent_self id=4294967295 name=OWN result=ok "
           "value=agent_id=3 agent_name=M7"]
    for i, n in CL:
        if mode == "refused":
            for p in ("attributes", "rate", "config", "parent", "permissions"):
                out.append("SCMI clock.%s id=%d name=%s result=denied value=-"
                           % (p, i, n))
            continue
        if mode == "granted":
            perm, restricted = "0xe0000000 state=1 parent=1 rate=1", 0
        else:
            perm, restricted = "0x00000000 state=0 parent=0 rate=0", 1
        out += [
            "SCMI clock.attributes id=%d name=%s result=ok value=0x00000001 "
            "on=1 restricted=%d sm_name=X" % (i, n, restricted),
            "SCMI clock.rate id=%d name=%s result=ok value=100000000Hz" % (i, n),
            "SCMI clock.config id=%d name=%s result=ok value=0x80000001 on=1"
            % (i, n),
            "SCMI clock.parent id=%d name=%s result=ok value=parent=0" % (i, n),
            "SCMI clock.permissions id=%d name=%s result=ok value=%s"
            % (i, n, perm)]
    for i, n in ((13, "DISPLAY"), (3, "CAMERA")):
        out.append("SCMI power.state id=%d name=%s result=ok "
                   "value=0x00000000(on)" % (i, n))
    scmi = [x for x in out if x.startswith("SCMI ")]
    ok = sum(1 for x in scmi if "result=ok" in x)
    den = sum(1 for x in scmi if "result=denied" in x)
    out.append("SCMI-PROBE SUMMARY queries=%d ok=%d denied=%d not_found=0 "
               "err=0 clocks=16 power_domains=2" % (len(scmi), ok, den))
    out.append("hwlm-imx95-m7-scmi-probe: done")
    return out


def put(name, text):
    here = os.path.dirname(os.path.abspath(__file__))
    with open(os.path.join(here, name), "w") as f:
        f.write(text)


for m in ("refused", "granted", "none"):
    put("full-%s.log" % m, "\n".join(build(m)) + "\n")
put("truncated.log", "\n".join(build("granted")[:40]) + "\n")
put("empty.log", "")
put("garbage.log", "\x01 hello world\nSCMI nonsense\nrandom ~~~ bytes\n")
