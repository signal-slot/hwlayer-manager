#!/bin/sh
# Host test: am62p-trace-extract.py on synthetic trace0 dumps from a ring that
# wrapped or was truncated. Cases marked FINDING lose text; the extractor keeps
# stdout and exit code but names the loss in a WARNING line on stderr.
# Run: sh scripts/am62p-trace-extract-wrap.test.sh
here=$(cd "$(dirname "$0")" && pwd)
tool=$here/am62p-trace-extract.py
root=$(mktemp -d "${TMPDIR:-.}/am62p-trace-wrap.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# Build the dumps. Lines are copies of the board test's console format.
python3 -I - "$root" <<'PY' || exit 2
import sys
r = sys.argv[1]
BAN = b"BEGIN hwlayer-manager board test am62p_r5f\n"
def sc(n, name):
    return ("SCENE %d %s: status 0 (expected 0), commits %d latched %d (+1, expected +1), presented yes, released 0 (expected 0): ok\n" % (n, name, n, n)).encode()
names = ["safety-only", "app-under-safety", "app-replaced", "safety-flipped", "app-off", "refused-no-safety", "refused-blank", "refused-foreign-safety"]
scenes = [sc(i + 1, n) for i, n in enumerate(names)]
RES = b"RESULT PASS (8 scenes, vsyncs 480)\n"
pre = b"board test: output enable 0\nboard test: backlight 0\n"
allsc = b"".join(scenes)
full = pre + BAN + allsc + RES
def w(name, b):
    open(r + "/" + name, "wb").write(b)
w("nowrap", full)
# older run's tail, cut in the middle of a SCENE line, then a whole new run
w("wrap-split-before-banner", scenes[5][9:] + scenes[6] + scenes[7] + RES + full)
# the wrap ate the banner and cut SCENE 1 in half
w("wrap-split-scene1", scenes[0][2:] + b"".join(scenes[1:]) + RES)
# the wrap ate the banner only; SCENE 1 is whole
w("wrap-no-banner", allsc + RES)
# older run's last line lost its newline: fragment glued to the banner
w("wrap-glued-banner", scenes[7][:60] + BAN + allsc + RES)
# dump ends inside SCENE 8 (writer was mid-line)
w("trunc-in-scene8", pre + BAN + b"".join(scenes[:7]) + scenes[7][:40])
# SCENE 4 broken in two by a newline inside the line
w("split-inside-run", pre + BAN + b"".join(scenes[:3]) + scenes[3][:20] + b"\n" + scenes[3][20:] + b"".join(scenes[4:]) + RES)
# RESULT cut in the middle
w("result-cut", pre + BAN + allsc + RES[:6])
w("nul-trailing", full + b"\0" * 4096)
w("nul-trailing-no-result", pre + BAN + allsc + b"\0" * 4096)
w("nul-inside-line", pre + BAN + b"".join(scenes[:3]) + scenes[3][:30] + b"\0\0\0" + scenes[3][30:] + b"".join(scenes[4:]) + RES)
w("no-result", pre + BAN + allsc)
w("two-results", pre + BAN + allsc + RES + scenes[0] + RES)
PY

run() { python3 -I "$tool" "$root/$1" > "$root/$1.out" 2> "$root/$1.err"; rc=$?; }
nscene() { grep -c '^SCENE ' "$root/$1.out"; }
last() { tail -n 1 "$root/$1.out"; }
# want NAME RC STDERR-PATTERN(empty = no stderr) SCENE-LINES
want() {
    run "$1"
    [ $rc -eq "$2" ] || { bad "$1: exit $rc, want $2"; return; }
    if [ -n "$3" ]; then
        grep -q "$3" "$root/$1.err" || { bad "$1: stderr lacks '$3': $(cat "$root/$1.err")"; return; }
    else
        [ ! -s "$root/$1.err" ] || { bad "$1: unexpected stderr"; return; }
    fi
    [ "$(nscene "$1")" -eq "$4" ] || { bad "$1: $(nscene "$1") SCENE lines, want $4"; return; }
    ok "$1: exit $2, $4 SCENE lines"
}

# 1 no wrap
want nowrap 0 "" 8
[ "$(last nowrap)" = "RESULT PASS (8 scenes, vsyncs 480)" ] && ok "nowrap: ends with RESULT" || bad "nowrap: last line"
[ "$(sed -n 1p "$root/nowrap.out" | cut -c1-5)" = BEGIN ] && ok "nowrap: output starts at banner" || bad "nowrap: first line"

# 2 wrap split a SCENE line before the banner: fragment dropped, run intact
want wrap-split-before-banner 0 "" 8
[ "$(grep -c '^SCENE 6 ' "$root/wrap-split-before-banner.out")" -eq 1 ] && ok "split-before-banner: only the new run, SCENE 6 once" || bad "split-before-banner: SCENE 6 count"

# 3 wrap ate the banner and split SCENE 1: no run start is recognised
want wrap-split-scene1 1 "no run found" 0
[ ! -s "$root/wrap-split-scene1.out" ] && ok "split-scene1: nothing on stdout" || bad "split-scene1: stdout not empty"

# 4 wrap ate only the banner: falls back to SCENE 1, output has no banner line
want wrap-no-banner 0 "" 8
[ "$(sed -n 1p "$root/wrap-no-banner.out" | cut -c1-7)" = "SCENE 1" ] && ok "no-banner: starts at SCENE 1" || bad "no-banner: first line"

# 5 FINDING: fragment glued to the banner (no newline between). The banner
# regex needs a word boundary, so the glued line is not a banner; the extractor
# falls back to SCENE 1 and the banner line is silently lost (exit 0).
want wrap-glued-banner 0 "^WARNING: banner glued" 8
if grep -q '^BEGIN ' "$root/wrap-glued-banner.out"; then
    bad "glued-banner: banner now recognised (behaviour changed; update the expectation)"
else
    ok "glued-banner (FINDING): banner merged with fragment and silently dropped, run still extracted"
fi

# 6 FINDING: truncated inside SCENE 8 after ": status ". The SCENE pattern
# only needs that prefix, so the cut line counts as present: the report is only
# "no RESULT line" and the partial line is not named. Nothing is printed.
want trunc-in-scene8 1 "^incomplete run: no RESULT line; missing SCENE 8; SCENE 8 line truncated: " 0
[ ! -s "$root/trunc-in-scene8.out" ] && ok "trunc-in-scene8: nothing on stdout" || bad "trunc-in-scene8: stdout not empty"

# 7 FINDING: a newline inside a SCENE line splits it; both halves fail the
# SCENE pattern; the run is reported incomplete but the halves are not named.
want split-inside-run 1 "missing SCENE 4" 0

# 8 RESULT cut: same as a missing RESULT
want result-cut 1 "no RESULT line" 0

# 9 trailing NUL padding: stripped, output equals the unpadded dump
want nul-trailing 0 "" 8
cmp -s "$root/nul-trailing.out" "$root/nowrap.out" && ok "nul-trailing: output equals nowrap" || bad "nul-trailing: differs from nowrap"
want nul-trailing-no-result 1 "no RESULT line" 0

# 10 FINDING: NULs inside a line are deleted, not treated as a break, so the
# line is silently repaired (halves rejoin) and exit is 0.
want nul-inside-line 0 "^WARNING: 1 NUL run" 8

# 11 missing RESULT
want no-result 1 "no RESULT line" 0
grep -qx 'incomplete run: no RESULT line' "$root/no-result.err" && ok "no-result: stderr is exactly the reason" || bad "no-result: stderr text"

# 12 FINDING: lines after the first RESULT of the last run are dropped
# silently (output stops at the first RESULT after the last banner).
want two-results 0 "^WARNING: 2 line(s) after the first RESULT dropped" 8
[ "$(grep -c '^RESULT ' "$root/two-results.out")" -eq 1 ] && ok "two-results: one RESULT printed, later lines dropped" || bad "two-results: RESULT count"

[ $fail -eq 0 ] && echo "all ok"
exit $fail
