#!/bin/sh
# Self-test of rt1170-copy-report.py. The logs it writes are SYNTHETIC: every
# number in them is made up. The one real input is the committed log of an
# EMULATED run (QEMU, not a board, not an RT1170).
set -u

here=$(cd "$(dirname "$0")" && pwd)
report=$here/rt1170-copy-report.py
readme=$here/rt1170-copy-report-README.md
source_c=$here/../tests/board/rt1170_copy_bench/src/main.c
emulated=$here/../tests/board/mps2_an500_copy_bench
dir=$(mktemp -d) || exit 1
trap 'rm -rf "$dir"' EXIT

fails=0
fail() {
    echo "FAIL: $*" >&2
    fails=$((fails + 1))
}

# Writes the synthetic logs through the printk formats of the app's source,
# after checking that they are those the report was written for; then damages
# every line of the good one.
cat >"$dir/gen.py" <<'PY'
import importlib.util
import re
import sys

sys.dont_write_bytecode = True
d, source, report, readme = sys.argv[1:5]
with open(source, encoding="utf-8") as f:
    text = re.sub(r"/\*.*?\*/", "", f.read(), flags=re.S)
found = []
for m in re.finditer(r'\bprintk\(\s*((?:(?:"(?:\\.|[^"\\])*"|PRI[du]64)\s*)+)', text):
    parts = re.findall(r'"((?:\\.|[^"\\])*)"|PRI([du])64', m.group(1))
    found.append("".join(s if not macro else macro for s, macro in parts).replace("\\n", "\n"))

ERRORS = [
    "BENCH-ERROR DWT has no cycle counter (CTRL=0x%08x)\n",
    "BENCH-ERROR DWT CYCCNT does not count\n",
    "BENCH-ERROR case=%s iteration %d took %u ms, CYCCNT may wrap\n",
    "BENCH-ERROR case=%s iteration %d counted %u cycles in %u ms of uptime, the cycle counter "
    "stopped or was changed\n",
    "BENCH-ERROR case=%s cycle counter stopped: DEMCR=0x%08x CTRL=0x%08x min=%u\n",
    "BENCH-ERROR case=%s%s the two paths differ, first at %u,%u: blend=0x%08x copy=0x%08x\n",
    "BENCH-ERROR case=%s warm-up returned %d, clean %d\n",
    "BENCH-ERROR case=%s iteration %d returned %d and %d, clean %d\n",
    "BENCH-ERROR case=%s D-cache is off, a clean would measure nothing\n",
    "BENCH-ERROR case=%s the timed calls left wrong pixels\n",
    "BENCH-ERROR case=%s%s does not fit its buffers or whole cache lines\n",
    "BENCH-ERROR start-up failed (abi=%d hz=%u)\n",
    "COPY-BENCH-DONE status=fail errors=1\n",
]
GOOD = dict(
    DWT="DWT lsr=0x%08x unlocked=%d ctrl=0x%08x count_check_cycles=%u read_overhead_cycles=%u\n",
    ROOTS="CLOCK m7_root_hz=%u sys_clock_hw_cycles_per_sec=%u SystemCoreClock=%u (unused)\n",
    CLOCK="CLOCK ns_from=m7_root hz=%u\n",
    CLOCK_SYS="CLOCK ns_from=sys_clock_hw_cycles_per_sec hz=%u (m7 root read 0)\n",
    CACHE="CACHE dcache=%s icache=%s ccr=0x%08x (board default, not changed by the app)\n",
    CHECK="CASE-CHECK case=%s%s %s blend_returned=%d copy_returned=%d pixels=%zu differ=%u "
          "blend_wrong=%u\n",
    SYNC="CASE-SYNC case=%s clean=dst rows=%u row_bytes=%zu calls=%u start=after_untimed_%s "
         "src_invalidate=none\n",
    RESULT="CASE-RESULT case=%s %s wrong=%u\n",
    CYCLES="CASE-CYCLES case=%s covered=%u min=%u median=%u max=%u\n",
    BENCH="BENCH case=%s dst=%ux%u src=%ux%u covered=%u path=%s ns_min=%u ns_median=%u "
          "ns_max=%u\n",
    COPY="COPY-BENCH path=%s case=%s dst=%ux%u src=%ux%u covered=%u cycles_min=%u "
         "cycles_median=%u cycles_max=%u ns_min=%u ns_median=%u ns_max=%u\n",
    MEM="CASE-MEM case=%s%s dst=%s src=%s map=none dst_surface=%ux%u at=%u,%u\n",
    APP="BENCH-INFO app=rt1170_copy_bench board=%s output=%ux%u iterations=%d\n",
    SDRAM="BENCH-INFO buffers sdram_dst=%p sdram_src=%p ref=%p\n",
    CHIP="BENCH-INFO buffers dtcm_dst=%p dtcm_src=%p ocram_dst=%p ocram_src=%p\n",
    PLACE="BENCH-INFO placement ce_blend=%p ce_blend_copy_opaque=%p main_stack=%p\n",
    ABI="BENCH-INFO abi_check_blend=%d\n",
    START="BENCH-INFO at=header uptime_ms=%d\n",
    HEADER="PRECOMPOSE-BENCH v1 date=@DATE@ soc=%s%s output=%ux%u format=XR24 iterations=%d\n",
    END="BENCH-INFO at=end uptime_ms=%d copy_lines=%u\n",
    BENCH_END="BENCH-END cases=%u\n",
    DONE="COPY-BENCH-DONE status=%s errors=%u\n",
)
expected = ERRORS + list(GOOD.values())
if sorted(found) != sorted(expected):
    for fmt in expected:
        if fmt not in found:
            print("not in src/main.c any more: %r" % fmt, file=sys.stderr)
    for fmt in found:
        if fmt not in expected:
            print("new in src/main.c: %r" % fmt, file=sys.stderr)
    sys.exit("the printk formats of src/main.c are not those the report reads")
flat = " ".join(text.split()) + " "
for needed in (
        "#define OUT_W 1280u ", "#define OUT_H 720u ", "#define SAMPLE_MAX_MS 4000u ",
        "#define UPTIME_SLACK_MS 2u ",
        "{OUT_W, OUT_H, &sdram}, {960, 540, &sdram}, {64, 64, &sdram}, {64, 64, &dtcm}, "
        "{64, 64, &ocram}, };",
        "return ((uint64_t)cycles * 1000000000ull + core_hz / 2u) / core_hz;",
        "cmed = samples[(ITERATIONS - 1) / 2]"):
    if needed not in flat:
        sys.exit("src/main.c no longer has: " + needed)

HZ = 996000000


def put(name, *values):
    fmt = GOOD[name].replace("%zu", "%d").replace("%p", "0x%x")
    return (fmt % values).rstrip("\n")


def make(board="mimxrt1170_evk@B/mimxrt1176/cm7", soc="nxp,mimxrt1176", m7=HZ, sys_hz=HZ, n=20,
         jitter=100, same_speed=False):
    """A whole synthetic run."""
    hz = m7 or sys_hz
    out = ["SYNTHETIC LOG made by rt1170-copy-report.test.sh: no board, no measurement",
           put("APP", board, 1280, 720, n),
           put("SDRAM", 0x80709000, 0x80385000, 0x80001000),
           put("CHIP", 0x20004000, 0x20000000, 0x20240000, 0x202c0000),
           put("PLACE", 0x30004286, 0x300045ae, 0x80a906e8),
           put("ABI", 1),
           put("ROOTS", m7, sys_hz, 696000000),
           put("CLOCK" if m7 else "CLOCK_SYS", hz),
           put("CACHE", "on", "on", 0x00070200),
           put("DWT", 3, 1, 0x40000001, 9000, 1),
           put("START", 45000),
           put("HEADER", *(("nxp,", soc[4:]) if soc.startswith("nxp,") else ("", soc)), 1280, 720,
               n)]
    for w, h, suffix, mem, full, cached in (
            (1280, 720, "", "SDRAM", 1, 1), (960, 540, "", "SDRAM", 1, 1),
            (64, 64, "", "SDRAM", 1, 1), (64, 64, ".dtcm", "DTCM", 0, 0),
            (64, 64, ".ocram", "OCRAM", 0, 1)):
        size, px = "%dx%d-opaque" % (w, h), w * h
        sw, sh = (1280, 720) if full else (w, h)
        out += [put("MEM", size, suffix, mem, mem, sw, sh, (sw - w) // 2, (sh - h) // 2),
                put("CHECK", size, suffix, "ok", px, px, sw * sh, 0, 0)]
        for sync in ("", "+sync") if cached else ("",):
            for op in ("blend", "copy"):
                name = "%s-%s%s%s" % (size, op, sync, suffix)
                if sync:
                    out.append(put("SYNC", name, h, w * 4, 1 if w == sw else h,
                                   "ce_blend" if op == "blend" else "ce_blend_copy_opaque"))
                out.append(put("RESULT", name, "ok", 0))
                lo = px * (10 if op == "blend" or same_speed else 4) + (px if sync else 0) + 7
                c = [lo, lo + (jitter // 2 if n > 2 else 0), lo + (jitter if n > 1 else 0)]
                ns = [(x * 10**9 + hz // 2) // hz for x in c]
                if op == "blend":
                    out += [put("CYCLES", name, px, *c),
                            put("BENCH", name, w, h, w, h, px, op + sync, *ns)]
                else:
                    out.append(put("COPY", op + sync, name, w, h, w, h, px, *c, *ns))
    return out + [put("END", 45000 + 3000, 9), put("BENCH_END", 9), put("DONE", "ok", 0)]


def write(name, lines, end="\r\n"):
    with open("%s/synthetic-%s.log" % (d, name), "wb") as f:
        f.write((end.join(lines) + end).encode("latin-1"))


def index(prefix, lines):
    return [i for i, s in enumerate(lines) if s.startswith(prefix)][0]


good = make()
write("good", good)
write("lf", good, "\n")
write("stamped", ["%d.%06d \x1b[0m%s\x00\x80" % (i, i, s) for i, s in enumerate(good)])
write("rev-a", make(board="mimxrt1170_evk@A/mimxrt1176/cm7"))
write("norev", make(board="mimxrt1170_evk/mimxrt1176/cm7"))
write("no-root", make(m7=0))
write("once", make(n=1))
write("same-speed", make(same_speed=True))
write("other-board", make(board="mps2/an500", soc="an500"))
write("cm4", make(board="mimxrt1170_evk@B/mimxrt1176/cm4"))


def edit(name, prefix, *changes, lines=good):
    """changes: old, new, old, new ..., on the first line with the prefix."""
    i = index(prefix, lines)
    line = lines[i]
    for old, new in zip(changes[::2], changes[1::2]):
        assert old in line, (name, line)
        line = line.replace(old, new, 1)
    write(name, lines[:i] + [line] + lines[i + 1:])


# Errors of the app, as it prints them.
fail = put("DONE", "fail", 1)
i = index("CASE-MEM case=960x540", good)
bad_check = put("CHECK", "960x540-opaque", "", "fail", 518400, 518400, 921600, 2, 0)
write("differ", good[:i + 1] + [bad_check, (ERRORS[5] % ("960x540-opaque", "", 160, 90, 0xffff0000,
                                                         0xffff0001)).rstrip("\n"), fail])
# Two calls that both do nothing: no BENCH-ERROR line.
write("nothing", good[:i + 1] + [put("CHECK", "960x540-opaque", "", "fail", 0, 0, 921600, 0,
                                     518400), fail])
write("stopped", good[:i + 2] + [(ERRORS[4] % ("960x540-opaque-blend", 0, 0x40000001, 0))
                                 .rstrip("\n"), fail])
write("error-cut", good[:i + 2] + ["BENCH-ERR", ERRORS[1].rstrip("\n")])
write("fail", good[:-1] + [fail])

# Cut, mixed up, two runs, another app.
write("empty", [])
write("nodone", good[:-1])
write("cut-half", good[:i + 2])
write("two", good + good)
write("order", good[:i] + [good[i + 1], good[i]] + good[i + 2:])
write("nocase", good[:i] + good[index("CASE-MEM case=64x64-opaque ", good):])
edit("app", "BENCH-INFO app", "rt1170_copy_bench", "rt1170_blend_bench")
edit("dated", "PRECOMPOSE", "@DATE@", "2027-01-02T00:00:00Z")

# Lines that contradict each other.
COPY = "COPY-BENCH path=copy case=64x64-opaque-copy "
BLEND = "CASE-CYCLES case=64x64-opaque-blend "
edit("damaged", COPY, "cycles_median=16441", "cycles_median=16?41")
edit("ns-copy", COPY, "ns_median=16507", "ns_median=16508")
edit("ns-blend", "BENCH case=64x64-opaque-blend ", "ns_median=41182", "ns_median=41183")
edit("cycles-blend", BLEND, "median=41017", "median=41018")
edit("v1", "BENCH case=64x64-opaque-blend ", "ns_max=", "ns_max=x")
edit("v1-count", "BENCH-END", "cases=9", "cases=8")
edit("covered", "BENCH case=64x64-opaque-blend ", "covered=4096", "covered=409")
edit("path", "BENCH case=64x64-opaque-blend ", "path=blend", "path=heap")
edit("standstill", COPY, "cycles_min=16391", "cycles_min=0", "ns_min=16457", "ns_min=0")
edit("unsorted", COPY, "cycles_min=16391", "cycles_min=16496", "ns_min=16457", "ns_min=16562")
edit("clock", "CLOCK ns_from", "hz=996000000", "hz=996000001")
edit("cache", "CACHE", "dcache=on", "dcache=off")
edit("cache-off", "CACHE", "dcache=on", "dcache=off", "0x00070200", "0x00060200")
edit("dwt-zero", "DWT ", "count_check_cycles=9000", "count_check_cycles=0")
edit("dwt-off", "DWT ", "ctrl=0x40000001", "ctrl=0x40000000")
edit("iterations", "BENCH-INFO app", "iterations=20", "iterations=21")
edit("one-sample", COPY, "cycles_max=16391", "cycles_max=16491", "ns_max=16457", "ns_max=16557",
     lines=make(n=1))
edit("soc", "PRECOMPOSE", "soc=nxp,mimxrt1176", "soc=an500")
edit("uptime", "BENCH-INFO at=end", "uptime_ms=48000", "uptime_ms=45500")

# The damage. Every line of the good log once lost, once doubled, once swapped
# with the next one: always refused. Then cut at every place, and every
# character once replaced: refused, or the damaged field is one of these.
# UNSEEN: accepted, and the report is the same. CHANGED: the report differs.
UNSEEN = {"sdram_dst", "sdram_src", "ref", "dtcm_dst", "dtcm_src", "ocram_dst", "ocram_src",
          "ce_blend", "ce_blend_copy_opaque", "main_stack", "SystemCoreClock",
          "sys_clock_hw_cycles_per_sec", "ccr", "lsr", "ctrl", "count_check_cycles",
          "read_overhead_cycles", "uptime_ms"}
CHANGED = {"board"}

spec = importlib.util.spec_from_file_location("report", report)
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)


def read(lines):
    """The report, or None if the log is refused."""
    try:
        return mod.report("2027-01-02", "x", mod.check(mod.parse("\n".join(lines).encode()),
                                                       "2027-01-02"))
    except mod.Bad:
        return None


whole = read(good)
assert whole
unseen, changed = set(), set()
tried = 0
for i, line in enumerate(good[1:], 1):
    for how, lines in (("without", good[:i] + good[i + 1:]),
                       ("with a doubled", good[:i + 1] + good[i:]),
                       ("with a swapped", good[:i] + good[i + 1:i + 2] + [line] + good[i + 2:])):
        if lines != good and read(lines) is not None:
            sys.exit("accepted %s line: %s" % (how, line))
    hurt = [(at, line[:at]) for at in range(len(line))]
    for at, c in enumerate(line):
        for new in {"0", "9", str((int(c) + 1) % 10)} - {c} if c.isdigit() else "?":
            hurt.append((at, line[:at] + new + line[at + 1:]))
    for at, damaged in hurt:
        tried += 1
        got = read(good[:i] + [damaged] + good[i + 1:])
        if got is not None:
            names = re.findall(r"(\w+)=", line[:at])
            (unseen if got == whole else changed).add(names[-1] if names else line)
assert tried > 10000, tried
if unseen != UNSEEN or changed != CHANGED:
    sys.exit("the limits are not the listed ones: unseen %s, changed %s" %
             (sorted(unseen ^ UNSEEN), sorted(changed ^ CHANGED)))
with open(readme, encoding="utf-8") as f:
    told = f.read()
for name in sorted(UNSEEN | CHANGED):
    if "`%s`" % name not in told:
        sys.exit("the README does not list the limit `%s`" % name)
PY
python3 -I "$dir/gen.py" "$dir" "$source_c" "$report" "$readme" || exit 1

run() {
    (cd "$dir" && python3 -I "$report" --date 2027-01-02 "$1" >out 2>err)
    rc=$?
}
# ok NAME: exit 0, output in $dir/out.
ok() {
    case_name=$1
    run "synthetic-$1.log"
    [ "$rc" -eq 0 ] || fail "$1: exit $rc: $(cat "$dir/err")"
}
has() {
    grep -qF -- "$1" "$dir/out" || fail "$case_name: output lacks: $1"
}
lacks() {
    ! grep -qF -- "$1" "$dir/out" || fail "$case_name: output has: $1"
}
# refused NAME REASON: exit 1, the reason on stderr, nothing on stdout.
refused() {
    run "synthetic-$1.log"
    [ "$rc" -eq 1 ] || fail "$1: exit $rc, not 1"
    [ ! -s "$dir/out" ] || fail "$1: output on stdout"
    grep -qF -- "$2" "$dir/err" || fail "$1: stderr: $(cat "$dir/err")"
}

ok good
has '# RT1170 opaque overlay: blend against copy, 2027-01-02'
lacks 'NOT AN RT1170'
has 'never counts toward M1 to M3'
has '| board | mimxrt1170_evk@B/mimxrt1176/cm7 |'
has '| core clock Hz (register reading) | 996000000 |'
# 64x64 in SDRAM: 40967, 41017, 41067 cycles at 996 MHz over 4096 pixels.
has 'Memory: destination and source in SDRAM. Overlay 64x64 on a 1280x720 surface, 4096 covered pixels.'
has '| ce_blend | blend | 41132 | 41182 | 41232 | 10.042 | 10.054 | 10.066 | 40967 / 41017 / 41067 |'
has '| ce_blend_copy_opaque | copy | 16457 | 16507 | 16557 | 4.018 | 4.030 | 4.042 | 16391 / 16441 / 16491 |'
has '| blend / copy | 2.49 | yes |'
has '| blend+sync / copy+sync | 2.20 | yes |'
has 'Memory: destination in OCRAM1, source in OCRAM2. Overlay 64x64 on a 64x64 surface'
has 'No `+sync` runs: DTCM is not cached.'
lacks 'not an effect'
[ "$(grep -c '^### ' "$dir/out")" -eq 5 ] || fail "good: not 5 cases"
[ "$(grep -c '^| ce_blend' "$dir/out")" -eq 18 ] || fail "good: not 18 runs"
cp "$dir/out" "$dir/good.out"
for same in lf stamped; do
    ok "$same"
    sed "s/synthetic-$same\.log/synthetic-good.log/" "$dir/out" | cmp -s - "$dir/good.out" ||
        fail "$same: the report changes"
done
for name in rev-a norev; do
    ok "$name"
    has '# RT1170 opaque overlay'
    has '| blend / copy | 2.49 | yes |'
done
ok no-root
has '| core clock Hz (build-time value, the M7 root read 0) | 996000000 |'
ok once
has '| timed calls per run | 1 |'
ok same-speed
has '| blend / copy | 1.00 | **no: not an effect** |'
for name in other-board cm4; do
    ok "$name"
    has 'NOT AN RT1170 RESULT'
    has '| 64x64-opaque.dtcm | destination and source in DTCM | 4096 | blend, copy |'
    for figure in 996000000 41182 41017 10.054 16507 2.49 'ns/' 'ratio of the medians'; do
        lacks "$figure"
    done
done

refused differ 'the app reported: BENCH-ERROR case=960x540-opaque the two paths differ'
refused nothing 'the app reported: CASE-CHECK case=960x540-opaque fail'
refused stopped 'the app reported: BENCH-ERROR case=960x540-opaque-blend cycle counter stopped'
refused error-cut 'the app reported: BENCH-ERROR DWT CYCCNT does not count'
refused fail 'status=fail errors=1, and no line that says what failed'
refused empty "no 'app' line"
refused nodone "no 'COPY-BENCH-DONE' line"
refused cut-half 'the log ends too early'
refused two 'more than one run'
refused order "'CASE-CHECK 960x540-opaque' line, but no 'CASE-MEM 960x540-opaque' line before it"
refused nocase "but no 'CASE-MEM 960x540-opaque' line before it"
refused app 'malformed, cut or unexpected line'
refused dated 'not a raw console log'
refused damaged 'malformed, cut or unexpected line'
refused ns-copy 'ns_median=16508, but the cycle count and hz gives 16507'
refused ns-blend 'ns_median=41183, but the cycle count and hz gives 41182'
refused cycles-blend 'ns_median=41182, but the cycle count and hz gives 41183'
# The reasons of precompose-bench-summary.py, with the line of the console log.
refused v1 'malformed BENCH line'
refused v1-count 'BENCH-END cases=8 but 9 BENCH lines'
refused covered 'covered=409, but'
refused path 'path=heap, but'
refused standstill 'the cycle counter stood still'
refused unsorted 'not min <= median <= max'
refused clock 'hz=996000001, but'
refused cache 'dcache=off, but ccr gives on'
refused cache-off 'the app refuses the +sync runs then'
refused dwt-zero 'the cycle counter did not count'
refused dwt-off 'the cycle counter did not count'
refused iterations 'iterations=20, but the BENCH-INFO app line gives 21'
refused one-sample 'cannot come from 1 samples'
refused soc 'soc=an500 does not belong to board='
refused uptime 'the timed calls alone take'

# The committed log of the emulated run: accepted, as not an RT1170, without
# any of its figures.
logs=0
for log in "$emulated"/qemu-run-*.txt; do
    logs=$((logs + 1))
    case_name=$(basename "$log")
    cp "$log" "$dir/$case_name" || exit 1
    run "$case_name"
    [ "$rc" -eq 0 ] || fail "$case_name: exit $rc: $(cat "$dir/err")"
    has '# Copy bench on mps2/an500, 2027-01-02: NOT AN RT1170 RESULT'
    figures=$(grep -aoE '(min|median|max|hz|per_sec|uptime_ms)=[0-9]+' "$log" | sed 's/.*=//' | sort -u)
    [ -n "$figures" ] || fail "$case_name: no figures found in the log"
    for figure in $figures; do
        ! grep -qwF -- "$figure" "$dir/out" || fail "$case_name: output has the figure $figure"
    done
done
[ "$logs" -eq 1 ] || fail "$logs emulated logs, not 1"

# Usage and read errors: exit 2.
for args in "synthetic-good.log" "--date 2027-13-01 synthetic-good.log" "--date 2027-01-02" \
    "--date 2027-01-02 missing.log" "--date 2027-01-02 synthetic-good.log synthetic-lf.log"; do
    # shellcheck disable=SC2086
    (cd "$dir" && python3 -I "$report" $args >out 2>err)
    rc=$?
    [ "$rc" -eq 2 ] || fail "usage '$args': exit $rc, not 2"
done

if [ "$fails" -ne 0 ]; then
    echo "rt1170-copy-report.test: $fails failures" >&2
    exit 1
fi
echo "rt1170-copy-report.test: all tests passed"
