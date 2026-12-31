#!/bin/sh
# Self-test of rt1170-clock-check.py with generated logs and times files.
# SYNTHETIC: every line and time is made up; nothing is a board run.
# Run: sh scripts/rt1170-clock-check.test.sh
here=$(cd "$(dirname "$0")" && pwd)
command -v python3 >/dev/null 2>&1 || { echo "skip: python3 missing"; exit 0; }
work=$(mktemp -d "${TMPDIR:-/tmp}/clock-check-test.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM

python3 -I - "$here/rt1170-clock-check.py" "$work" <<'PY'
import os, subprocess, sys

script, work = sys.argv[1:]
failed = []
HZ = 996000000


def log_lines(app="BENCH", ms=(45000, 105000), hz=HZ, sys_hz=HZ):
    first = "start" if app in ("LATCH", "LCDIFV2") else "header"
    if app == "LATCH":
        clock = ["LATCH-INFO core_hz=%d sys_clock_hw_cycles_per_sec=%d "
                 "lcdif_root_hz=1" % (hz, sys_hz)]
    elif app == "LCDIFV2":
        clock = ["LCDIFV2-PROBE v1 board=x core_hz=%d panel=1x1" % hz]
    else:
        clock = ["CLOCK m7_root_hz=%d sys_clock_hw_cycles_per_sec=%d "
                 "SystemCoreClock=0 (unused)" % (hz, sys_hz),
                 "CLOCK ns_from=m7_root hz=%d" % hz]
    tail = " main_stack_size=8192 main_stack_unused=1" if app in ("ENGINE", "FRAME") else ""
    return (["*** Booting Zephyr OS build v4.5.0 ***"] + clock +
            ["%s-INFO at=%s uptime_ms=%d" % (app, first, ms[0]), "a figure line",
             "%s-INFO at=end uptime_ms=%d%s" % (app, ms[1], tail),
             "%s-DONE status=ok" % app])


def run(name, rc, lines=None, host=60.0, args=(), times=None, expect="",
        newline="\r\n"):
    """The host interval between the two uptime lines is `host` seconds."""
    lines = lines if lines is not None else log_lines()
    if times is None:
        t, seen = [], 0
        for line in lines:
            end = "at=end " in line
            seen += end
            t.append(50.0 + (host if seen else 0.0))
        times = "".join("%.6f %d\n" % (v, n) for n, v in enumerate(t, 1))
    log, tf = os.path.join(work, name + ".log"), os.path.join(work, name + ".times")
    with open(log, "wb") as f:
        f.write(b"".join(l.encode("latin-1") + newline.encode() for l in lines))
    with open(tf, "w") as f:
        f.write(times)
    r = subprocess.run([sys.executable, "-I", script, log, tf] + list(args),
                       capture_output=True, text=True, timeout=20)
    out = r.stdout + r.stderr
    ok = r.returncode == rc and expect in out and "Traceback" not in out
    print(("ok: " if ok else "FAIL: ") + name)
    if not ok:
        print("  exit %d, wanted %d\n%s" % (r.returncode, rc, out))
        failed.append(name)


for app in ("BENCH", "ENGINE", "PRODUCER", "FRAME", "LATCH", "LCDIFV2"):
    run("agrees-" + app, 0, log_lines(app), expect="ratio board/host: 1.000000")
    run("wrong-" + app, 1, log_lines(app), host=60.0 * 1.03, expect="DISAGREES")

# The clock really is 3 % low, then 3 % high: the board's uptime runs with it.
run("slow-clock", 1, host=61.8, expect="-2.913 %")
run("fast-clock", 1, host=58.2, expect="+3.093 %")
run("within-limit", 0, host=60.08, expect="resolves: 0.168 %")
run("beyond-limit", 1, host=60.12)
run("latency-option", 0, host=61.8, args=("--latency", "2", "--max-resolution", "5"))
run("resolution-option", 2, host=60.0, args=("--max-resolution", "0.1"), expect="too short")
# The root clock differs from the build's: the ns figures follow the root.
run("other-root-right", 0, log_lines(hz=797000000), host=60.0 * HZ / 797000000,
    expect="expected ratio: 0.800201")
run("other-root-wrong", 1, log_lines(hz=797000000), host=60.0)
run("lf-only-and-noise", 0, ["\xff\x00noise"] + log_lines(), newline="\n")

run("too-short", 2, log_lines(ms=(45000, 47000)), host=2.0, expect="too short")
run("under-latency", 2, log_lines(ms=(45000, 45010)), host=0.01, expect="too short")
run("zero-host", 2, host=0.0, expect="too short")
# Far enough off to be told even from a short interval.
run("short-but-far-off", 1, log_lines(ms=(45000, 47000)), host=3.0)


def without(text, app="BENCH"):
    return [l for l in log_lines(app) if text not in l]


run("no-header", 2, without("at=header"), expect="0 'BENCH-INFO at=header'")
run("no-end", 2, without("at=end"), expect="0 'BENCH-INFO at=end'")
run("no-uptime", 2, without("uptime_ms"), expect="no uptime line")
run("no-clock", 2, without("ns_from"), expect="ns_from")
run("no-sys-clock", 2, without("sys_clock"), expect="sys_clock")
run("no-latch-clock", 2, without("core_hz", "LATCH"), expect="core_hz")
run("two-runs", 2, log_lines() + log_lines(), expect="need 1")
run("cut-uptime", 2, [l.replace("uptime_ms=105000", "uptime_ms=") for l in log_lines()])
reboot = log_lines()
reboot.insert(4, reboot[0])
run("reboot", 2, reboot, expect="booted again")
run("times-short", 2, times="1.0 1\n", expect="not of the same capture")
n = len(log_lines())
run("times-garbage", 2, times="x\n" * n, expect="bad entry")
run("times-backwards", 2, times="".join("%d.0 %d\n" % (n - i, i + 1) for i in range(n)),
    expect="backwards")
run("negative-latency", 2, args=("--latency", "-1"))
run("nan-latency", 2, args=("--latency", "nan"))

sys.exit(1 if failed else 0)
PY
