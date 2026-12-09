#!/bin/sh
# Host test for m3-report-fill.py. Synthetic inputs only; no board.
# Run: sh scripts/m3-report-fill.test.sh
# Everything lives in a temporary directory; docs/m3-am62p-report.md is never
# written.

here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/.." && pwd)
fill=$here/m3-report-fill.py

base=${TMPDIR:-$repo/target}
mkdir -p "$base" || exit 2
w=$(mktemp -d "$base/m3-report-fill.XXXXXX") || exit 2
trap 'rm -rf "$w"' EXIT HUP INT TERM

die() {
    echo "FAIL: $1" >&2
    exit 1
}

cd "$w" || exit 2
mkdir photos verdicts

# console: NUL bytes, a trace prefix, a repeated scene (the last one wins)
{
    printf 'BEGIN test\000\n'
    printf '[ 1.0] SCENE 1 old: status 0 (expected 0), commits 9 latched 9 (+1, expected +1), presented yes, released 0 (expected 0): ok\n'
    printf 'SCENE 1 safety-only: status 0 (expected 0), commits 1 latched 1 (+1, expected +1), presented yes, released 0 (expected 0): ok\n'
    printf 'SCENE 2 app-under-safety: status 0 (expected 0), commits 4 latched 4 (+3, expected +3), presented yes, released 1 (expected 1): ok\n'
    printf 'SCENE 3 app-replaced: status 0 (expected 0), commits 5 latched 5 (+1, expected +1), presented yes, released 1 (expected 1): ok\n'
    printf 'SCENE 4 safety-flipped: status 0 (expected 0), commits 6 latched 6 (+1, expected +1), presented yes, released 1 (expected 1): ok\n'
    printf 'SCENE 5 app-off: status 0 (expected 0), commits 7 latched 7 (+1, expected +1), presented yes, released 1 (expected 1): ok\n'
    printf 'SCENE 6 refused-no-safety: status -16 (expected -16), commits 7 latched 7 (+0, expected +0), presented -, released 0 (expected 0): ok\n'
    printf 'SCENE 7 refused-blank: status -16 (expected -16), commits 7 latched 7 (+0, expected +0), presented -, released 0 (expected 0): ok\n'
    printf 'SCENE 8 refused-foreign-safety: status -16 (expected -16), commits 7 latched 7 (+0, expected +0), presented -, released 0 (expected 0): ok\n'
    printf 'RESULT PASS (8 scenes, vsyncs 61)\n'
} >console.txt

cat >board-info.md <<'EOF'
| Item | Value |
| --- | --- |
| os-release PRETTY_NAME | Fake Torizon 7.9.9 |
| os-release BUILD_ID | 99 |
| kernel release (uname -r) | 6.6.99-fake |
| kernel version (uname -v) | #1 SMP PREEMPT Mon Jan 1 00:00:00 UTC 2001 |
| device-tree model | Fake Verdin AM62P on Fake Carrier |
| drm card0-LVDS-1 | status: disconnected; modes: none; edid name: none |
| drm card0-HDMI-A-1 | status: connected; modes: 1280x800 1024x768 ; edid name: FAKE PANEL |
| remoteproc remoteproc0 | name: r5f; state: offline; firmware: fake-fw |
EOF

cat >torizon.txt <<'EOF'
DATE 2001-02-03T04:05:06Z
OS_ID torizon
OS_PRETTY_NAME Fake Torizon 7.9.9
KERNEL 6.6.99-fake
SYSTEMD running
TORIZON UP
EOF

n=1
while [ "$n" -le 8 ]; do
    printf 'PNG' >"photos/photo-scene$n.png"
    printf 'PASS  left   measured (1,2,3) expected (1,2,3) distance 0.0 tol 5.0\nVERDICT: PASS\n' \
        >"verdicts/scene$n.txt"
    n=$((n + 1))
done
printf 'FAIL  left   measured (1,2,3) expected (9,9,9) distance 9.0 tol 5.0\nPASS  right x\nVERDICT: FAIL\n' \
    >verdicts/scene4.txt
printf 'BLOCKED no camera frame\n' >verdicts/scene5.txt

run() { python3 -I "$fill" --date 2001-02-03 "$@"; }
args="--console console.txt --board-info board-info.md --torizon-check torizon.txt --photos photos --verdicts verdicts"
text="--text image=fake-image --text route=fake-route --text build-inputs=fake-inputs --text composition=fake-comp --text fixes=none --text stopped=fake-stopped --text restored=fake-restored --text rebooted=yes"

# 1. everything given: exit 0, no placeholder, checker accepts
run $args $text >full.md 2>full.err
rc=$?
[ "$rc" = 0 ] || { cat full.err >&2; die "full run exit $rc, want 0"; }
grep -q '<[^<>]*>' full.md && die "placeholders remain in the full report"
# the template's own image links (m3-am62p/sceneN.png) must resolve next to the report
mkdir m3-am62p
n=1
while [ "$n" -le 8 ]; do
    printf 'PNG' >"m3-am62p/scene$n.png"
    n=$((n + 1))
done
sh "$here/check-m3-report.sh" full.md >chk.out 2>&1 || { cat chk.out >&2; die "check-m3-report rejects the filled report"; }
echo "ok: full run, check-m3-report accepts"

has() { grep -F -q -- "$1" full.md || die "report lacks: $1"; }
has 'SCENE 1 safety-only:'
has 'Date: 2001-02-03'
has 'Board: Fake Verdin AM62P on Fake Carrier'
has 'BSP: Fake Torizon 7.9.9, build 99'
has 'Kernel: 6.6.99-fake'
has 'FAKE PANEL, mode 1280x800'
has 'card0-HDMI-A-1'
has '| 4 | 6 | 6 | yes |'
has 'Latched equals commits in every scene.'
has '- Scene 8 (refused-foreign-safety): status -16, expected'
has '- Scene 2: released 1 (expected 1)'
# The template has no '- Photo N:' lines any more (it carries image links
# m3-am62p/sceneN.png itself), so the filler has no photo line to fill.
has '![scene 3](m3-am62p/scene3.png)'
has 'camera-check PASS 1 of 1 checks pass'
has 'camera-check FAIL 1 of 2 checks pass; failed: left'
has 'camera-check BLOCKED no camera frame'
has 'Torizon up over ssh: yes, TORIZON UP'
grep -F -q 'commits 9' full.md && die "an overridden scene line was kept"
grep -F -q '[trace]' full.md && die "[trace] marker left"
grep -F -q 'Filled by' full.md && die "Filled by line left"
echo "ok: values"

# 2. no author text, no scene 3 verdict, no scene 7 photo: exit 1, listed
rm verdicts/scene3.txt photos/photo-scene7.png
run $args >part.md 2>part.err
rc=$?
[ "$rc" = 1 ] || die "partial run exit $rc, want 1"
grep -q 'no usable camera-check verdict for scene 3' part.err || die "scene 3 verdict not reported"
grep -q 'no photograph for scene 7' part.err || die "scene 7 photo not reported"
grep -q 'unfilled .*Image:\|unfilled .*file name, size' part.err || die "image placeholder not listed"
grep -F -q 'Scene 3: camera-check <PASS|FAIL|SKIP|BLOCKED> <detail>' part.md || die "scene 3 placeholder not kept"
echo "ok: partial run exit 1, placeholders listed"

# 3. a missing console scene keeps its template line and is listed
grep -a -v '^SCENE 5 ' console.txt >c2.txt
run --console c2.txt >c2.md 2>c2.err
[ "$?" = 1 ] || die "missing scene: exit not 1"
grep -q 'no SCENE 5' c2.err || die "missing SCENE 5 not reported"
grep -F -q '[trace] SCENE 5 <name>' c2.md || die "SCENE 5 template line not kept"
echo "ok: missing scene"

# 4. board secrets in an input are redacted
fakeip=$(printf '%s.%s.%s.%s' 10 9 8 7)
fakelogin=$(printf '%s@%s' root somebox)
sed "s/^KERNEL .*/KERNEL 6.6.99-fake host $fakeip $fakelogin/" torizon.txt >tz2.txt
run --torizon-check tz2.txt >tz2.md 2>/dev/null
grep -F -e "$fakeip" -e "$fakelogin" tz2.md && die "secret not redacted"
grep -F -q '[redacted]' tz2.md || die "no [redacted] marker"
echo "ok: redaction"

# 5. a torizon-check that is not UP is reported as such
sed 's/^TORIZON UP/TORIZON NOT-UP ssh failed/' torizon.txt >tz3.txt
run --torizon-check tz3.txt >tz3.md 2>tz3.err
grep -F -q 'Torizon up over ssh: NO, TORIZON NOT-UP ssh failed' tz3.md || die "NOT-UP not stated"
echo "ok: NOT-UP"

# 6. input errors: exit 2
python3 -I "$fill" --console console.txt >/dev/null 2>&1
[ "$?" = 2 ] || die "no --date: exit not 2"
run --console missing.txt >/dev/null 2>&1
[ "$?" = 2 ] || die "missing console file: exit not 2"
python3 -I "$fill" --date 20010203 >/dev/null 2>&1
[ "$?" = 2 ] || die "bad date: exit not 2"
run --bogus x >/dev/null 2>&1
[ "$?" = 2 ] || die "unknown option: exit not 2"
run --text nokey=x >/dev/null 2>&1
[ "$?" = 2 ] || die "bad --text key: exit not 2"
echo "ok: input errors"

echo "m3-report-fill: all ok"
