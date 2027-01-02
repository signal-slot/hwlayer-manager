#!/bin/sh
# Self-test of rt1170-scanout-report.py. The hand-written logs are SYNTHETIC:
# every number in them is made up. The real inputs are the two committed logs of
# EMULATED runs (QEMU, not a board, not an RT1170), a good one and one with a
# fault. It also damages every line of a good synthetic log and checks that the
# reader refuses it or prints the same report, but for the list LIMITS below.
#
# Usage: rt1170-scanout-report.test.sh [--list]
# --list also prints every damaged copy that is within a limit.
set -u

here=$(cd "$(dirname "$0")" && pwd)
report=$here/rt1170-scanout-report.py
source_c=$here/../tests/board/rt1170_scanout_bench/src/main.c
emulated=$here/../tests/board/mps2_an500_scanout_bench
dir=$(mktemp -d) || exit 1
trap 'rm -rf "$dir"' EXIT

fails=0
fail() {
    echo "FAIL: $*" >&2
    fails=$((fails + 1))
}

# Writes the synthetic logs through the printk formats of the app's source,
# after checking that they are those the report was written for.
cat >"$dir/gen.py" <<'EOF'
import re
import sys

d, source = sys.argv[1:3]
with open(source, encoding="utf-8") as f:
    text = re.sub(r"/\*.*?\*/", "", f.read(), flags=re.S)
found = []
for m in re.finditer(r'\bprintk\(\s*((?:(?:"(?:\\.|[^"\\])*"|PRI[du]64)\s*)+)', text):
    parts = re.findall(r'"((?:\\.|[^"\\])*)"|PRI([du])64', m.group(1))
    found.append("".join(s or macro for s, macro in parts).replace("\\n", "\n"))

EXPECTED = [
    "SCANOUT-ERROR ",
    "SCANOUT-BOOT app=rt1170_scanout_bench starting display drivers\n",
    "SCANOUT-DWT lsr=0x%08x unlocked=%d ctrl=0x%08x count_check_cycles=%u\n",
    "SCANOUT-STATE when=%s ctrl=0x%08x run=%d dotclk=%d ctrl1=0x%08x cur_buf=0x%08x "
    "next_buf=0x%08x vdctrl4=0x%08x stat=0x%08x\n",
    "SCANOUT-BUS semc_bmcr0=0x%08x semc_bmcr1=0x%08x semc_sdramcr0=0x%08x semc_sdramcr1=0x%08x "
    "semc_sdramcr2=0x%08x semc_sdramcr3=0x%08x lcdif_ctrl2=0x%08x\n",
    "SCANOUT-FRAME frames=%u period_ns=%d nominal_ns=%d scan_bytes=%u\n",
    "SCANOUT-CHECK case=%s phase=%d %s covered=%d pixels=%u bad=%u\n",
    "SCANOUT-BLOCK case=%s block=%d scan=%s state_ok=%d ctrl_before=0x%08x ctrl_after=0x%08x "
    "frame_done=%d vsync=%d bus_error=%d crc=0x%08x n=%d mean_cycles=%u underflow_calls=%u "
    "underflow_gaps=%u\n",
    "SCANOUT-CASE case=%s covered=%u scan=%s n=%u min=%u median=%u max=%u ns_min=%d "
    "ns_median=%d ns_max=%d\n",
    "SCANOUT-DIFF case=%s of=%s_minus_%s median_cycles=%d median_ns=%d permille=%d\n",
    "SCANOUT-INFO display_blanking_off returned %d\n",
    "SCANOUT-MEM case=%s mem=%s dst=0x%08x dst_surface=%ux%u at=%u,%u src=0x%08x map=0x%08x "
    "map_words=%u\n",
    "SCANOUT-INFO display=%s ready=%d panel=%s ready=%d\n",
    "SCANOUT-CLOCK core_hz=%u sys_clock_hw_cycles_per_sec=%u lcdif_root_hz=%u semc_root_hz=%u\n",
    "SCANOUT-CACHE dcache=%s icache=%s ccr=0x%08x\n",
    "SCANOUT-BENCH v1 app=rt1170_scanout_bench board=%s soc=%s panel=%s output=%ux%u "
    "scan_format=%s samples=%d blocks=%d\n",
    "SCANOUT-INFO scan_buf=0x%08x ce_blend=0x%08x main_stack=0x%08x\n",
    "SCANOUT-INFO at=start uptime_ms=%d\n",
    "SCANOUT-INFO at=end uptime_ms=%d\n",
    "SCANOUT-DONE status=%s errors=%u\n",
]
if found != EXPECTED:
    for fmt in EXPECTED:
        if fmt not in found:
            print("not in src/main.c any more: %r" % fmt, file=sys.stderr)
    for fmt in found:
        if fmt not in EXPECTED:
            print("new in src/main.c: %r" % fmt, file=sys.stderr)
    sys.exit("the printk formats of src/main.c are not those the report reads")
flat = " ".join(text.split()) + " "
for needed in (
        "#define SMALL 64u ", "#define PERIOD_FRAMES 120u ",
        "#define BLOCKS (4 * CONFIG_SCANOUT_BENCH_ROUNDS) ",
        "return (c * 1000000000ll + half) / (int64_t)core_hz;",
        "d, to_ns(d), d * 1000 / mb);", "uint32_t median = v[(n - 1) / 2];",
        "bool on = b % 4 == 1 || b % 4 == 2;", "run_block(&j, b + 1, on ? SCAN_ON : SCAN_OFF, out)",
        "{PANEL_W, PANEL_H, OPAQUE, false}, {PANEL_W, PANEL_H, PREMUL, false}, "
        "{PANEL_W / 2, PANEL_H / 2, BENCH_OPAQUE, false}, "
        "{PANEL_W / 2, PANEL_H / 2, BENCH_PREMUL100, false}, "
        "{PANEL_W / 2, PANEL_H / 2, BENCH_PREMUL25, false}, {SMALL, SMALL, PREMUL, false}, "
        "{SMALL, SMALL, PREMUL, true}, {PANEL_W, PANEL_H, READ, false}, };"):
    if needed not in flat:
        sys.exit("src/main.c no longer has: " + needed)

(ERROR, BOOT, DWT, STATE, BUS, FRAME, CHECK, BLOCK, CASE, DIFF, BLANK, MEM, DEVICES, CLOCK, CACHE,
 HEADER, ADDRESSES, START, END, DONE) = found
HZ, LCDIF = 996000000, 58666666
SCAN_BUF = 0x80002000
ACTIVE, STOPPED = 0x000A0321, 0x00080320
CRC = 0x1234ABCD
# name: covered, dst surface, at, map words, median cycles off, what on adds
CASES = {
    "720x1280-opaque": (921600, (720, 1280), (0, 0), 0, 90000000, 9000000),
    "720x1280-premul": (921600, (720, 1280), (0, 0), 2560, 120000000, 10000000),
    "360x640-opaque": (230400, (720, 1280), (180, 320), 0, 22000000, 2000000),
    "360x640-premul100": (230400, (720, 1280), (180, 320), 640, 30000000, 2500000),
    "360x640-premul25": (57600, (720, 1280), (180, 320), 640, 9000000, 700000),
    "64x64-premul": (4096, (720, 1280), (328, 608), 64, 500000, 40000),
    "64x64-premul.dtcm": (4096, (64, 64), (0, 0), 64, 300000, 1000),
    "720x1280-read": (921600, (720, 1280), (0, 0), 0, 8000000, 2000000),
}


def ns(c):
    return (abs(c) * 10**9 + HZ // 2) // HZ * (-1 if c < 0 else 1)


def make(board="mimxrt1170_evk@B/mimxrt1176/cm7", soc="mimxrt1176", panel="himax,hx8394",
         clocks=762 * 1312, fmt="XRGB8888", samples=16, blocks=8, blanking=False, flows=None,
         pre_shift=None, on_add=None, crc_of=None, dcache=True, start=45000):
    """A whole synthetic run. flows: case -> (calls, gaps) of each on block;
    pre_shift, on_add: case -> cycles; crc_of: case -> CRC of its on blocks."""
    flows, pre_shift, on_add, crc_of = (x or {} for x in (flows, pre_shift, on_add, crc_of))
    total = 0
    out = ["SYNTHETIC LOG made by rt1170-scanout-report.test.sh: no board, no measurement",
           BOOT,
           HEADER % (board, soc, panel, 720, 1280, fmt, samples, blocks),
           DEVICES % ("lcd-controller@40804000", 1, "panel@0", 1),
           CLOCK % (HZ, HZ, LCDIF, 198000000),
           CACHE % (("on", "on", 0x00070200) if dcache else ("off", "on", 0x00060200)),
           DWT % (3, 1, 0x40000001, 9000),
           ADDRESSES % (SCAN_BUF, 0x30004C64, 0x80A935C8),
           START % start]
    if blanking:
        out.append(BLANK % -88)
    out += [STATE % ("never_started", STOPPED, 0, 0, 0x04007000, 0, 0, 0x2D0, 0),
            BUS % (0x80, 0x81, 0x80000F31, 0x00662322, 0x00010A0D, 0x21210408, 0x00700000)]
    period = clocks * HZ // LCDIF

    def spread(median):
        return median // 50

    def block(name, number, scan, median):
        nonlocal total
        total += samples * (median + 2 * period)
        calls, gaps = flows.get(name, (0, 0)) if scan == "on" else (0, 0)
        ctrl, on = (ACTIVE, 1) if scan == "on" else (STOPPED, 0)
        crc = 0 if scan == "pre" else crc_of.get(name, CRC) if scan == "on" else CRC
        return BLOCK % (name, number, scan, 1, ctrl, ctrl, on, on, 0, crc, samples,
                        median + number * 7, calls, gaps)

    def case(name, covered, scan, n, median):
        lo, hi = median - spread(median), median + spread(median)
        return CASE % (name, covered, scan, n, lo, median, hi, ns(lo), ns(median), ns(hi))

    def diff(name, a, ma, b, mb):
        d = ma - mb
        return DIFF % (name, a, b, d, ns(d), abs(d) * 1000 // mb * (-1 if d < 0 else 1))

    for name, (covered, size, at, words, off, _) in CASES.items():
        dtcm = name.endswith("dtcm")
        base = 0x20000000 if dtcm else 0x80386000
        out += [MEM % (name, "DTCM" if dtcm else "SDRAM", base + 0x390000 * (not dtcm) + 0x1100,
                       *size, *at, base + 0x100, base if words else 0, words),
                CHECK % (name, 1, "ok", covered, size[0] * size[1], 0),
                block(name, 0, "pre", off + pre_shift.get(name, 0))]
    out += [STATE % ("started", ACTIVE, 1, 1, 0x04007000, SCAN_BUF, SCAN_BUF, 0x2D0, 0),
            FRAME % (120, ns(period + 50), ns(period), 720 * 1280 * (4 if fmt == "XRGB8888" else 2)),
            STATE % ("stopped", STOPPED, 0, 0, 0x04007000, SCAN_BUF, SCAN_BUF, 0x2D0, 0)]
    for name, (covered, size, _, _, off, add) in CASES.items():
        pre, on = off + pre_shift.get(name, 0), off + on_add.get(name, add)
        out.append(CHECK % (name, 2, "ok", covered, size[0] * size[1], 0))
        out += [block(name, b, "on" if b % 4 in (2, 3) else "off", on if b % 4 in (2, 3) else off)
                for b in range(1, blocks + 1)]
        out += [case(name, covered, "pre", samples, pre),
                case(name, covered, "off", blocks // 2 * samples, off),
                case(name, covered, "on", blocks // 2 * samples, on),
                diff(name, "on", on, "off", off), diff(name, "off", off, "pre", pre)]
    total += 200 * period
    out += [END % (start + total * 1000 // HZ + 3000), DONE % ("ok", 0)]
    return [s.rstrip("\n") for s in out]


def write(name, lines, end="\r\n"):
    with open("%s/synthetic-%s.log" % (d, name), "wb") as f:
        f.write((end.join(lines) + end).encode("latin-1"))


def index(prefix, lines):
    return [i for i, s in enumerate(lines) if s.startswith(prefix)][0]


good = make()
write("good", good)
write("lf", good, "\n")
write("stamped", ["%d.%06d %s\x00\x80" % (i, i, s) for i, s in enumerate(good)])
write("noboot", [s for s in good if not s.startswith("SCANOUT-BOOT")])
write("rm68200", make(panel="raydium,rm68200", clocks=792 * 1312, fmt="RGB565", samples=8,
                      blocks=4, blanking=True))
write("underflow", make(flows={"720x1280-premul": (16, 3), "64x64-premul": (0, 2)}))
write("off-pre", make(pre_shift={"720x1280-opaque": -4000000, "360x640-opaque": 100000}))
write("control", make(on_add={"64x64-premul.dtcm": 30000}))
write("faster", make(on_add={"64x64-premul": -100000, "720x1280-read": -3000}))
write("crc", make(crc_of={"64x64-premul": 0x99}))
write("nocache", make(dcache=False))
write("other-board", make(board="mps2/an500", soc="an500",
                          flows={"720x1280-premul": (16, 3)}))
write("damage-plain", make(blocks=4, blanking=True, flows={"360x640-opaque": (16, 12)}))


def edit(name, prefix, old, new, lines=good):
    i = index(prefix, lines)
    assert old in lines[i], (name, lines[i])
    write(name, lines[:i] + [lines[i].replace(old, new, 1)] + lines[i + 1:])


# Errors of the app.
failed = (DONE % ("fail", 1)).rstrip("\n")
i = index("SCANOUT-FRAME", good)
write("nostop", good[:i + 1] + [ERROR + "the controller did not stop in 200 ms, CTRL=0x00000001",
                                good[-2], failed])
write("error-cut", good[:i] + [ERROR + "no frame-done flag for 200 ms, CTRL=0x0 CTRL1=0x0"])
write("fail", good[:-1] + [failed])

# Cut, doubled, mixed up.
write("empty", [])
write("nodone", good[:-1])
write("cut-half", good[:i])
write("cut-end", good[:-1] + [good[-1][:-2]])
write("noheader", [s for s in good if not s.startswith("SCANOUT-BENCH")])
j = index("SCANOUT-BLOCK case=360x640-opaque block=3", good)
write("cut-line", good[:j] + [good[j][:90]] + good[j + 1:])
write("noblock", good[:j] + good[j + 1:])
write("order", good[:j] + [good[j + 1], good[j]] + good[j + 2:])
write("two", good + good)

# Lines that contradict each other.
B = "SCANOUT-BLOCK case=720x1280-premul block="
C = "SCANOUT-CASE case=720x1280-premul covered=921600 scan="
F = "SCANOUT-DIFF case=720x1280-premul of="
edit("soc", "SCANOUT-BENCH", "soc=mimxrt1176", "soc=an500")
edit("panel", "SCANOUT-BENCH", "himax,hx8394", "himax,hx8395")
edit("samples", "SCANOUT-BENCH", "samples=16", "samples=15")
edit("blocks", "SCANOUT-BENCH", "blocks=8", "blocks=4")
edit("blocks-odd", "SCANOUT-BENCH", "blocks=8", "blocks=9")
edit("ready", "SCANOUT-INFO display=", "ready=1 panel", "ready=0 panel")
edit("clock", "SCANOUT-CLOCK", "core_hz=996", "core_hz=969")
edit("lcdif", "SCANOUT-CLOCK", "lcdif_root_hz=58666666", "lcdif_root_hz=58666966")
edit("cache", "SCANOUT-CACHE", "dcache=on", "dcache=off")
edit("dwt", "SCANOUT-DWT", "count_check_cycles=9000", "count_check_cycles=0")
edit("running", "SCANOUT-STATE when=stopped", "ctrl=0x00080320 run=0", "ctrl=0x00080321 run=1")
edit("buffer", "SCANOUT-STATE when=started", "cur_buf=0x80002000", "cur_buf=0x80003000")
edit("frames", "SCANOUT-FRAME", "frames=120", "frames=12")
edit("period", "SCANOUT-FRAME", "period_ns=170", "period_ns=150")
edit("bytes", "SCANOUT-FRAME", "scan_bytes=3686400", "scan_bytes=1843200")
edit("mem", "SCANOUT-MEM case=64x64-premul.dtcm", "mem=DTCM", "mem=SDRAM")
edit("pixels-bad", "SCANOUT-CHECK case=720x1280-premul", "bad=0", "bad=3")
# What the call covered before premul25 counted only the rows that it blends.
edit("covered", "SCANOUT-CHECK case=360x640-premul25", "covered=57600", "covered=230400")
edit("state", B + "2", "ctrl_after=0x000a0321", "ctrl_after=0x00080321")
edit("state-off", B + "1", "frame_done=0", "frame_done=1")
edit("bus-error", B + "2", "bus_error=0", "bus_error=1")
edit("n", B + "2", "n=16", "n=17")
edit("calls", B + "2", "underflow_calls=0", "underflow_calls=17")
edit("mean", B + "2", "mean_cycles=130000014", "mean_cycles=140000014")
# Inside min and max, but too far from the median.
edit("mean-fit", B + "0", "mean_cycles=120000000", "mean_cycles=117700000")
edit("case-n", C + "on", "n=64", "n=16")
edit("case-order", C + "pre", "median=120000000", "median=130000000")
edit("case-ns", C + "pre", "ns_median=120481928", "ns_median=120481929")
edit("diff", F + "on", "median_cycles=10000000", "median_cycles=10000001")
edit("diff-ns", F + "on", "median_ns=10040161", "median_ns=10040160")
edit("permille", F + "on", "permille=83", "permille=84")
edit("uptime", "SCANOUT-INFO at=end", good[-2].split("=")[-1], "60000")
edit("errors", "SCANOUT-DONE", "errors=0", "errors=1")
EOF
python3 -I "$dir/gen.py" "$dir" "$source_c" || exit 1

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
# refused_log FILE REASON: exit 1, the reason on stderr, nothing on stdout.
refused_log() {
    run "$1"
    [ "$rc" -eq 1 ] || fail "$1: exit $rc, not 1"
    [ ! -s "$dir/out" ] || fail "$1: output on stdout"
    grep -qF -- "$2" "$dir/err" || fail "$1: stderr: $(cat "$dir/err")"
}
refused() {
    refused_log "synthetic-$1.log" "$2"
}

ok good
has '# RT1170 blend with the scanout off and on, 2027-01-02'
lacks 'NOT AN RT1170'
has 'never counts toward M1 to M3'
has '| board | mimxrt1170_evk@B/mimxrt1176/cm7 |'
has '| core clock Hz (register reading) | 996000000 |'
has '| frame period, mean of 120, us | 17041.141 |'
has '| frame period from the clocks, us | 17041.090 |'
has '| SEMC clock root Hz | 198000000 |'
has '| SEMC SDRAMCR3 | 0x21210408 |'
has '| LCDIF CTRL2 | 0x00700000: BURST_LEN_8=1, outstanding requests field=3 |'
has '| 720x1280-premul | off | 64 | 118072.289 | 120481.928 | 122891.566 | 117600000 / 120000000 / 122400000 |'
has '| 720x1280-premul | 10040.161 | 10000000 | 5220.884 | yes | 1.0833 | 0.000 | 0 | 4819.277 | 0, 0 |'
has 'No underflow, one frame CRC, and neither off_minus_pre nor the DTCM control is larger'
has '| 720x1280-read (reads only, no blend) | on |'
has '1 - off / on = 20.0 % is a lower limit'
cp "$dir/out" "$dir/good.out"
for same in lf stamped noboot; do
    ok "$same"
    sed "s/synthetic-$same\.log/synthetic-good.log/" "$dir/out" | cmp -s - "$dir/good.out" ||
        fail "$same: the report changes"
done
ok rm68200
has '| panel | raydium,rm68200 |'
has '| buffer on screen | RGB565, 1843200 bytes per frame |'
has '| blocks per case | 1 pre, 2 off, 2 on |'
has '| display_blanking_off returned | -88 |'
ok underflow
has '**720x1280-premul: starved the panel.** The FIFO underflowed with the scanout on, in 64 timed calls and 12 waits before one. Its time with the scanout on is not one that fits.'
has '**64x64-premul: starved the panel.** The FIFO underflowed with the scanout on, in 0 timed calls and 8 waits before one. None of them in a timed call.'
has '| **starved the panel: 64, 12** |'
lacks '720x1280-opaque: starved'
ok off-pre
has '**720x1280-opaque: off_minus_pre is not small: 4016.064 us, and the spread is 3614.458 us.**'
has 'Compare on with pre: 13052.209 us.'
lacks '360x640-opaque: off_minus_pre is not small'
has '| -100.402 | -100000 |'
ok control
has '**The DTCM control 64x64-premul.dtcm moves too: on_minus_off is 30.120 us, and the spread is 13.253 us.**'
ok faster
has '| 64x64-premul | -100.402 | -100000 | 20.080 | yes | 0.8000 |'
has 'it gives no share of bus time'
lacks 'lower limit'
ok crc
has '**The frame CRC is not the same in all on blocks without an underflow**'
ok nocache
has '**The D-cache was off.**'

refused nostop 'the app reported: SCANOUT-ERROR the controller did not stop in 200 ms'
refused error-cut 'the app reported: SCANOUT-ERROR no frame-done flag'
refused fail 'SCANOUT-DONE status=fail errors=1, and no SCANOUT-ERROR line'
refused empty 'no SCANOUT-BENCH v1 line'
refused nodone 'no SCANOUT-DONE line'
refused cut-half 'no SCANOUT-DONE line'
refused cut-end 'malformed or cut line'
refused noheader 'not the header line'
refused cut-line 'malformed or cut line'
refused noblock "but no 'block 360x640-opaque 3' line before it"
refused order "but no 'block 360x640-opaque 3' line before it"
refused two 'more than one run'
refused soc 'soc=an500, but the board gives mimxrt1176'
refused panel 'panel=himax,hx8395 is none of'
refused samples 'n=16, but the header gives 15'
refused blocks 'of a case or block that the header does not give'
refused blocks-odd 'blocks=9, the app takes multiples of 4'
refused ready 'a display device is not ready'
refused clock 'differ by more than 0.1 %'
refused lcdif 'the panel'"'"'s timing with lcdif_root_hz'
refused cache 'dcache=off, but'
refused dwt 'the cycle counter did not count'
refused running 'run and dotclk=(1, 0), but stopped gives (0, 0)'
refused buffer 'cur_buf=0x80003000, but scan_buf gives'
refused frames 'frames=12, but'
refused period 'more than 1 % from nominal_ns'
refused bytes 'scan_bytes=1843200, but'
refused mem 'mem=SDRAM, but'
refused pixels-bad 'the pixel check failed'
refused covered 'covered=230400, but the case gives 57600'
refused state 'not in the state of scan=on'
refused state-off 'not in the state of scan=off'
refused bus-error 'not in the state of scan=on'
refused n 'n=17, but'
refused calls 'underflow_calls=17, more than n=16'
refused mean 'is not between the min'
refused mean-fit 'do not fit the mean_cycles of its blocks'
refused case-n 'n=16, but the header gives 64'
refused case-order 'not min <= median <= max'
refused case-ns 'ns_median=120481929, but'
refused diff 'median_cycles=10000001, but'
refused diff-ns 'median_ns=10040160, but'
refused permille 'permille=84, but'
refused uptime 'the blocks alone take'
refused errors 'errors=1, but'

# A log of another board: no clock, cycle count, time or register of it is in
# the report.
cat >"$dir/notiming.py" <<'EOF'
import re
import sys

values = set()
for line in open(sys.argv[1], encoding="latin-1"):
    f = dict(re.findall(r"(\w+)=(\S+)", line))
    if re.match("SCANOUT-(CLOCK|BUS|CASE|DIFF|FRAME|BLOCK)", line):
        values |= {v for k, v in f.items()
                   if k not in ("case", "covered", "scan", "n", "scan_bytes", "of", "block")}
values = {v for v in values if len(v.lstrip("-")) >= 4}
text = open(sys.argv[2], encoding="utf-8").read()
words = set(re.findall(r"[\w.-]+", text))
if len(values) < 50:
    sys.exit("only %d values found" % len(values))
if values & words or re.search(r"\b(us|ns|ms|Hz|cycles)\b(?! count)", text):
    sys.exit("timing in the report: %s" % sorted(values & words))
EOF
no_timing() {
    python3 -I "$dir/notiming.py" "$1" "$dir/out" || fail "$case_name: see above"
}
ok other-board
has '# Scanout bench on mps2/an500, 2027-01-02: NOT AN RT1170 RESULT'
has '**720x1280-premul: starved the panel.**'
has '| 720x1280-premul | 921600 | 16 / 64 / 64 | 64, 12 |'
no_timing "$dir/synthetic-other-board.log"
# That check can fail.
ok good
! python3 -I "$dir/notiming.py" "$dir/synthetic-good.log" "$dir/out" 2>/dev/null ||
    fail "the check for timing is blind"

# The committed emulated logs.
for log in qemu-run-2027-01-02.txt qemu-run-never-stops-2027-01-02.txt; do
    cp "$emulated/$log" "$dir/$log" || exit 1
done
case_name=qemu-run-2027-01-02.txt
run "$case_name"
[ "$rc" -eq 0 ] || fail "$case_name: exit $rc: $(cat "$dir/err")"
has '# Scanout bench on mps2/an500, 2027-01-02: NOT AN RT1170 RESULT'
no_timing "$dir/$case_name"
refused_log qemu-run-never-stops-2027-01-02.txt \
    'the app reported: SCANOUT-ERROR the controller did not stop in 200 ms'

# Usage and read errors: exit 2.
for args in "synthetic-good.log" "--date 2027-13-01 synthetic-good.log" "--date 2027-01-02" \
    "--date 2027-01-02 missing.log" "--date 2027-01-02 synthetic-good.log synthetic-lf.log"; do
    # shellcheck disable=SC2086
    (cd "$dir" && python3 -I "$report" $args >out 2>err)
    rc=$?
    [ "$rc" -eq 2 ] || fail "usage '$args': exit $rc, not 2"
done

# Every line of a good log removed and damaged, one damage per copy.
cat >"$dir/damage.py" <<'EOF'
import collections
import importlib.util
import multiprocessing
import re
import sys

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("reader", sys.argv[1])
reader = importlib.util.module_from_spec(spec)
spec.loader.exec_module(reader)
with open(sys.argv[2], encoding="ascii") as f:
    LINES = f.read().split("\n")[:-1]

# The known limits: (line, field, ways). A damage of these changes the report,
# and no other line shows it. The reasons are in the README; a change there goes
# here too. Each way of each entry must be reached, or the run fails.
CHAR = ("lost", "changed")
BLANKING = "SCANOUT-INFO display_blanking_off"
LIMITS = (
    ("SCANOUT-BENCH", "board", CHAR),
    ("SCANOUT-CLOCK", "lcdif_root_hz", ("changed",)),
    ("SCANOUT-CLOCK", "semc_root_hz", CHAR + ("cut",)),
    (BLANKING, None, ("removed",)),
    (BLANKING, "SCANOUT-INFO", CHAR + ("cut",)),
    (BLANKING, "-88", CHAR + ("cut",)),
    ("SCANOUT-BUS", "semc_bmcr0", ("changed",)),
    ("SCANOUT-BUS", "semc_bmcr1", ("changed",)),
    ("SCANOUT-BUS", "semc_sdramcr0", ("changed",)),
    ("SCANOUT-BUS", "semc_sdramcr1", ("changed",)),
    ("SCANOUT-BUS", "semc_sdramcr2", ("changed",)),
    ("SCANOUT-BUS", "semc_sdramcr3", ("changed",)),
    ("SCANOUT-BUS", "lcdif_ctrl2", ("changed",)),
    ("SCANOUT-FRAME", "period_ns", ("changed",)),
    ("SCANOUT-BLOCK", "crc", ("changed",)),
    ("SCANOUT-BLOCK", "underflow_calls", CHAR),
    ("SCANOUT-BLOCK", "underflow_gaps", CHAR + ("cut",)),
)


def field_at(line, at):
    """The name of the key=value word at a column, or the word itself."""
    for m in re.finditer(r"\S+", line):
        if m.start() <= at < m.end():
            return m.group().partition("=")[0]
    return None


def others(char):
    if char.isdigit():
        return sorted({"0", "9", str((int(char) + 1) % 10), str((int(char) + 9) % 10)} - {char})
    nxt = [chr(ord(char) + 1)] if char.isalpha() and char not in "zZ" else []
    return nxt + ["?"]


def copies(i):
    """(way, field, damaged lines) of every damaged copy of line i."""
    line, before, after = LINES[i], LINES[:i], LINES[i + 1:]
    yield "removed", None, before + after
    yield "doubled", None, before + [line, line] + after
    if after:
        yield "swapped", None, before + [after[0], line] + after[1:]
        yield "joined", None, before + [line + after[0]] + after[1:]
    for at in range(1, len(line)):
        yield "cut", field_at(line, at), before + [line[:at]] + after
    for at, char in enumerate(line):
        field = field_at(line, at)
        yield "lost", field, before + [line[:at] + line[at + 1:]] + after
        for new in others(char):
            yield "changed", field, before + [line[:at] + new + line[at + 1:]] + after


def read(lines):
    """(report, None), or (None, why there is none)."""
    try:
        data = ("\n".join(lines) + "\n").encode()
        return reader.report("2027-01-02", "x.log", reader.check(reader.parse(data))), None
    except reader.Bad as e:
        return None, "refused" if str(e) else "refused without a reason"
    except Exception as e:  # a traceback is a failure, not a refusal
        return None, "exception %r" % e


WHOLE, why = read(LINES)
if WHOLE is None:
    sys.exit("the whole log is not accepted: %s" % why)


def try_line(i):
    """Counts of each (way, field, result), with one example each."""
    tally = {}
    for way, field, damaged in copies(i):
        out, result = read(damaged)
        if out is not None:
            result = "same" if out == WHOLE else "changed"
        if result in ("refused", "same"):
            way = field = None
        count, example = tally.get((way, field, result), (0, damaged[i] if i < len(damaged) else ""))
        tally[way, field, result] = (count + 1, example)
    return i, tally


with multiprocessing.get_context("fork").Pool() as pool:
    results = pool.map(try_line, [i for i, s in enumerate(LINES) if reader.MARK.search(s)],
                       chunksize=1)
total, fails, reached = collections.Counter(), [], set()
for i, tally in results:
    for (way, field, result), (count, example) in tally.items():
        if result == "changed":
            for n, (prefix, name, ways) in enumerate(LIMITS):
                if LINES[i].startswith(prefix) and field == name and way in ways:
                    result = "limit"
                    reached.add((n, way))
                    if "--list" in sys.argv:
                        print("limit: %s %s, %d copies, such as: %s" % (way, field, count, example))
                    break
        total[result] += count
        if result not in ("refused", "same", "limit"):
            fails.append("%s, %s: %s, %d copies, such as: %s" % (way, field, result, count, example))
for n, (prefix, name, ways) in enumerate(LIMITS):
    fails += ["known limit that no damage reaches: %s, %s, %s" % (prefix, name, way)
              for way in ways if (n, way) not in reached]
for text in fails[:40]:
    print("FAIL: " + text, file=sys.stderr)
print("damage: %d copies, %d refused, %d with the same report, %d within a known limit, %d "
      "failures" % (sum(total.values()), total["refused"], total["same"], total["limit"],
                    len(fails)))
sys.exit(1 if fails else 0)
EOF
python3 -I "$dir/damage.py" "$report" "$dir/synthetic-damage-plain.log" "$@" || fail "damage: see above"

if [ "$fails" -ne 0 ]; then
    echo "rt1170-scanout-report.test: $fails failures" >&2
    exit 1
fi
echo "rt1170-scanout-report.test: all tests passed"
