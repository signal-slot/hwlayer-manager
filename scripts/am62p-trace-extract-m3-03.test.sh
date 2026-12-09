#!/bin/sh
# Host test: am62p-trace-extract.py on synthetic trace0 dumps that carry the
# M3-03 console (scenes 9 to 12, tests/board/am62p_r5f_m3_03). The console below
# is a captured copy of scripts/check-am62p-m3-03-c.sh on the host (fake panel,
# default M3_* constants); it is not a board result. Checks that every
# SCENE 9..12, SWEEP, BURST, HOLD and RESULT line survives a whole buffer, a
# wrapped one and a long burst log, within the buffer size of prj.conf and the
# size check scripts/check-am62p-trace-size.sh.
# Run: sh scripts/am62p-trace-extract-m3-03.test.sh
here=$(cd "$(dirname "$0")" && pwd)
tool=$here/am62p-trace-extract.py
size_check=$here/check-am62p-trace-size.sh
conf=$here/../tests/board/am62p_r5f_m3_03/prj.conf
root=$(mktemp -d "${TMPDIR:-.}/am62p-trace-m3-03.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
py() { python3 -I "$@"; }

cat > "$root/console.txt" <<'CONSOLE'
BEGIN hwlayer-manager board test am62p_r5f_m3_03 (scenes 9-12, draft)
SETUP: panel 96x48, safety stride 384, commits 0 latched 0
SCENE 9 producer-stop-start: status 0 (expected 0), commits 2 latched 2 (+2, expected +2), presented yes, released 0 (expected 0), busy retries 0: ok
SCENE 9 producer-stop-a: status -33 (expected -33), commits 2 (+0, expected +0): ok
SCENE 9 producer-stop-a: stopped for 10 vsyncs, commits 2 latched 2 (+0, expected +0), events 0 (expected 0), buffer 2 state 0 (expected 0): ok
HOLD 9 producer-stop-a: expect app blue, safety rect left; the magenta half-drawn frame must not appear
PANEL 9 producer-stop-a: every pixel as expected
SCENE 9 producer-stop-a-restart: status 0 (expected 0), commits 3 latched 3 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
HOLD 9 producer-stop-a-restart: expect app green, safety rect left
PANEL 9 producer-stop-a-restart: every pixel as expected
SCENE 9 producer-stop-b: stopped for 10 vsyncs, commits 3 latched 3 (+0, expected +0), events 0 (expected 0), buffer 1 state 1 (expected 1): ok
HOLD 9 producer-stop-b: expect app green, safety rect left; the yellow frame must not appear
PANEL 9 producer-stop-b: every pixel as expected
SCENE 9 producer-stop-c: status 0 (expected 0), commits 4 latched 4 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
SCENE 9 producer-stop-c: stopped for 63 vsyncs, commits 4 latched 4 (+0, expected +0), events 0 (expected 0), buffer 1 state 3 (expected 3): ok
HOLD 9 producer-stop-c: expect app yellow, safety rect left
PANEL 9 producer-stop-c: every pixel as expected
SCENE 9 producer-stop-c-restart: status 0 (expected 0), commits 6 latched 6 (+2, expected +2), presented yes, released 2 (expected 2), busy retries 0: ok
HOLD 9 producer-stop-c-restart: expect app blue, safety rect right
PANEL 9 producer-stop-c-restart: every pixel as expected
SWEEP 10 offset 0 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 2000 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 4000 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 6000 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 8000 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 10000 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 12000 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 14000 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15800 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15810 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15820 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15830 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15840 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15850 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15860 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15870 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15880 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15890 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15900 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15910 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15920 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15930 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15940 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15950 us: before 0 mid-write 1 dropped 0, busy retries 0: ok
SWEEP 10 offset 15960 us: before 0 mid-write 1 dropped 0, busy retries 0: ok
SWEEP 10 offset 15970 us: before 0 mid-write 1 dropped 0, busy retries 0: ok
SWEEP 10 offset 15980 us: before 0 mid-write 1 dropped 0, busy retries 0: ok
SWEEP 10 offset 15990 us: before 0 mid-write 1 dropped 0, busy retries 0: ok
SWEEP 10 offset 16000 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16010 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16020 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16030 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16040 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16050 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16060 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16070 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16080 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16090 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16100 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16110 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16120 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16130 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16140 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16150 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16160 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16170 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16180 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16190 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SCENE 10 flip-sweep: period 16000 us, offsets 48 x 1, before 20 mid-write 5 dropped 23, busy retries 0, commits 102 latched 102, failed runs 0: ok
HOLD 10 flip-sweep: expect app blue, safety rect right
PANEL 10 flip-sweep: every pixel as expected
BURST 11 rep 0: presents 3, crossed a frame start no, dropped 2 presented 1, released 3 (expected 3), commits +4 (expected +4), busy retries 0: ok
BURST 11 rep 1: presents 3, crossed a frame start no, dropped 2 presented 1, released 3 (expected 3), commits +4 (expected +4), busy retries 0: ok
BURST 11 rep 2: presents 3, crossed a frame start no, dropped 2 presented 1, released 3 (expected 3), commits +4 (expected +4), busy retries 0: ok
BURST 11 rep 3: presents 3, crossed a frame start no, dropped 2 presented 1, released 3 (expected 3), commits +4 (expected +4), busy retries 0: ok
SCENE 11 burst: 4 bursts of 3, 0 crossed a frame start: ok
HOLD 11 burst: expect app blue, safety rect right; the other application colour must not stay on
PANEL 11 burst: every pixel as expected
SCENE 11 burst-long: presents 64, accepted 64, busy 0, queue full 0, other 0 (expected 0), commits 203 latched 203: ok
HOLD 11 burst-long: expect app blue, safety rect left
PANEL 11 burst-long: every pixel as expected
FLUSH 12 cache-flush: 9216 bytes, start aligned yes, length aligned yes (line 32 bytes), returned 0: ok
SCENE 12 cache-flush: status 0 (expected 0), commits 204 latched 204 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
HOLD 12 cache-flush: expect app green, safety rect left
PANEL 12 cache-flush: every pixel as expected
SCENE 12 skipped (host): cache-no-flush: the fake panel reads the buffers directly, so a missing cache clean cannot show
RESULT PASS (scenes 9-12, 12b skipped on the host, flush errors 0, vsyncs 277)
CONSOLE

size=$(sed -n 's/^CONFIG_RAM_CONSOLE_BUFFER_SIZE=\([0-9]*\).*/\1/p' "$conf")
[ -n "$size" ] && [ "$size" -gt 0 ] && ok "trace buffer size $size read from prj.conf" || { bad "no buffer size in prj.conf"; size=16384; }
used=$(wc -c < "$root/console.txt" | tr -d ' ')
[ "$used" -lt "$size" ] && ok "console $used bytes fits the $size byte buffer" || bad "console $used bytes does not fit $size"

# Dumps. A ring dump: newest text first up to the first NUL, older tail after
# it only when the ring has wrapped; the rest is NUL padding.
python3 -I - "$root" "$size" <<'PY' || exit 2
import sys
r, size = sys.argv[1], int(sys.argv[2])
con = open(r + "/console.txt", "rb").read()
lines = con.splitlines(keepends=True)
def w(name, b):
    open(r + "/" + name, "wb").write(b)
def pad(b):
    return b + b"\0" * (size - len(b))
pre = b"board test: output enable 0\n"
w("whole", pad(pre + con))
w("exact", con[-size:] if len(con) > size else pad(con))
# wrapped: an older run's tail, cut mid-line, behind the new run
w("wrap-tail-after", pad(con + lines[-4][5:] + lines[-3]))
# the older tail holds SCENE lines: a newer run mixed with an older one
w("wrap-stale", pad(con + lines[-9][20:] + b"".join(lines[-8:])))
# wrapped: the dump starts inside an older line and the whole new run follows
w("wrap-cut-start", pad(lines[40][30:] + b"".join(lines[41:]) + con))
# the ring overwrote the banner and the SETUP line
w("wrap-no-banner", pad(b"".join(lines[2:])))
# NUL padding inside the dump between older bytes and the run
w("nul-gap", pad(b"\0\0\0\0" + con))
# no RESULT yet / a scene missing
w("no-result", pad(b"".join(lines[:-2])))
w("no-scene11", pad(b"".join(l for l in lines if not l.startswith(b"SCENE 11 ") and not l.startswith(b"BURST 11"))))
w("cut-in-scene", pad(b"".join(lines[:-9]) + lines[-9][:50]))
# long burst log: a burst log that grows with the burst-long event count
# (M3_BURST_LONG_N = 64 by default) printed one line per event
ev = [("BURST 11 event %d: submit %d us, accepted yes, released %d, commits +1: ok\n" % (i, 100 + i, i)).encode() for i in range(64)]
i = next(k for k, l in enumerate(lines) if l.startswith(b"SCENE 11 burst-long:"))
long = b"".join(lines[:i]) + b"".join(ev) + b"".join(lines[i:])
w("long.console", long)
w("long", pad(long))
# the same, 1.5 times the default event count, still below the buffer
ev96 = [("BURST 11 event %d: submit %d us, accepted yes, released %d, commits +1: ok\n" % (j, 100 + j, j)).encode() for j in range(96)]
long96 = b"".join(lines[:i]) + b"".join(ev96) + b"".join(lines[i:])
w("long96.console", long96)
w("long96", pad(long96))
PY

body() { sed -n '/^BEGIN/,/^RESULT/p' "$1"; }
body "$root/console.txt" > "$root/want"
n=$(grep -c . "$root/want")

check_whole() {  # name dump want
    py "$tool" "$2" > "$root/$1.out" 2> "$root/$1.err"; rc=$?
    [ $rc -eq 0 ] && ok "$1 exits 0" || { bad "$1 exit $rc: $(cat "$root/$1.err")"; return; }
    cmp -s "$root/$1.out" "$3" && ok "$1 equals the console, line for line" || bad "$1 differs from the console"
    for pat in 'SCENE 9 ' 'SCENE 10 ' 'SCENE 11 ' 'SCENE 12 ' 'HOLD ' 'SWEEP 10 ' 'BURST 11 ' 'PANEL ' 'RESULT '; do
        a=$(grep -c "^$pat" "$3"); b=$(grep -c "^$pat" "$root/$1.out")
        [ "$a" -eq "$b" ] || bad "$1 lost $pat lines ($b of $a)"
    done
}
check_whole whole "$root/whole" "$root/want"
check_whole exact "$root/exact" "$root/want"
check_whole wrap-tail-after "$root/wrap-tail-after" "$root/want"
grep -q 'dropped' "$root/wrap-tail-after.err" && ok "wrap-tail-after: older tail named in a warning" || bad "wrap-tail-after: no warning"
check_whole wrap-cut-start "$root/wrap-cut-start" "$root/want"
check_whole nul-gap "$root/nul-gap" "$root/want"

# the console's own count of lines
[ "$(grep -c '^SCENE 9 ' "$root/want")" -ge 1 ] && [ "$(grep -c '^HOLD ' "$root/want")" -eq 9 ] \
    && ok "console has SCENE 9 and 9 HOLD lines ($n lines)" || bad "console shape"
[ "$(tail -n 1 "$root/whole.out" | cut -c1-11)" = "RESULT PASS" ] && ok "whole ends with RESULT PASS" || bad "whole last line"

# banner lost: starts at SCENE 9 producer-stop-start, SETUP lost with it
py "$tool" "$root/wrap-no-banner" > "$root/nb.out" 2> "$root/nb.err"; rc=$?
if [ $rc -eq 0 ] && [ "$(head -n 1 "$root/nb.out" | cut -c1-8)" = "SCENE 9 " ] \
    && [ "$(grep -c '^SCENE ' "$root/nb.out")" -eq "$(grep -c '^SCENE ' "$root/want")" ]; then
    ok "no banner: the run starts at SCENE 9"
else bad "no banner (rc $rc): $(cat "$root/nb.err")"; fi

# incomplete runs are refused with a reason
py "$tool" "$root/no-result" > "$root/o" 2> "$root/e"; rc=$?
[ $rc -eq 1 ] && grep -q 'no RESULT' "$root/e" && [ ! -s "$root/o" ] && ok "no RESULT: exit 1" || bad "no RESULT (rc $rc)"
py "$tool" "$root/no-scene11" > "$root/o" 2> "$root/e"; rc=$?
[ $rc -eq 1 ] && grep -q 'missing SCENE 11' "$root/e" && ok "missing scene 11: exit 1" || bad "missing scene 11 (rc $rc): $(cat "$root/e")"
py "$tool" "$root/cut-in-scene" > "$root/o" 2> "$root/e"; rc=$?
[ $rc -eq 1 ] && grep -q 'no RESULT' "$root/e" && ok "dump cut in the last lines: exit 1" || bad "cut dump (rc $rc)"

# a long burst log keeps every line, below the buffer size
for k in long long96; do
    lsz=$(wc -c < "$root/$k.console" | tr -d ' ')
    [ "$lsz" -le "$size" ] && ok "$k console $lsz bytes is within $size" || bad "$k console $lsz bytes over $size"
    body "$root/$k.console" > "$root/$k.want"
    check_whole "$k" "$root/$k" "$root/$k.want"
    [ "$(grep -c '^BURST 11 event' "$root/$k.out")" -eq "$(grep -c '^BURST 11 event' "$root/$k.want")" ] \
        && ok "$k keeps every burst event line" || bad "$k lost burst event lines"
done
py "$tool" "$root/wrap-stale" > "$root/o" 2> "$root/e"; rc=$?
[ $rc -eq 1 ] && grep -q 'stale run refused' "$root/e" && ok "older SCENE tail behind the run: refused as stale" || bad "stale tail (rc $rc)"
# a ring too small for the long log loses the start, and the extractor says so
python3 -I - "$root" <<'PY'
import sys
r = sys.argv[1]
b = open(r + "/long96.console", "rb").read()
open(r + "/small", "wb").write(b[-(len(b) // 2):])
PY
py "$tool" "$root/small" > "$root/o" 2> "$root/e"; rc=$?
[ $rc -ne 0 ] && ok "buffer too small: refused (exit $rc), not a silent partial run" || bad "half buffer accepted"

# the size check of check-am62p-trace-size.sh against the prj.conf size
mkdir "$root/src"
printf '#define TRACE_BUFFER_SIZE %s\n' "$size" > "$root/src/trace.h"
sh "$size_check" -c "$root/console.txt" -s "$root/src" > "$root/sz.out" 2>&1; rc=$?
[ $rc -eq 0 ] && grep -q 'TRACE-SIZE PASS' "$root/sz.out" && ok "trace-size check passes: $(cat "$root/sz.out")" || bad "trace-size check (rc $rc): $(cat "$root/sz.out")"

[ $fail -eq 0 ] && echo "all ok"
exit $fail
