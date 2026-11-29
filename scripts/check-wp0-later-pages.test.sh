#!/bin/sh
# Self-test for check-wp0-later-pages.sh.
# Run: bash scripts/check-wp0-later-pages.test.sh   (plain sh also works)
#
# Each case gets its own fixture root under a mktemp directory:
# $root/<case>/docs/observed/<page>.md plus the log directory it names.
# Good and bad pages are written here; the checker runs on the case root.
# Layout contract of the pages: scripts/check-wp0-later-pages-README.md.

set -u
here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-wp0-later-pages.sh
[ -f "$script" ] || { echo "FAIL checker missing: $script"; exit 2; }
root=$(mktemp -d "${TMPDIR:-/tmp}/cwpl-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0

# case CASE PAGE: mkdir CASE/docs/observed and its log dir for PAGE.md.
newcase() { mkdir -p "$root/$1/docs/observed/$2"; }
# pagepath CASE PAGE
ppath() { echo "$root/$1/docs/observed/$2.md"; }

# bcm PAGE / imx PAGE: a complete conforming page.
bcm() {
    cat > "$1" <<'EOF'
# BCM2712 (Raspberry Pi 5): WP0 Later scenarios

Kernel: 6.18.50+rpt-rpi-2712

These runs are portability evidence and count toward no milestone.

## Results

| Scenario | Verdict | Detail |
|---|---|---|
| video-ui | PASS | NV12 layer on an overlay plane under an ARGB UI layer, committed for real and shown |
| priority-hold | not measured | no priority-capable client was available in this session |
| producer-crash | BLOCKED | the external producer binary was not cross-built for this run |
EOF
}
imx() {
    cat > "$1" <<'EOF'
# Verdin iMX95: WP0 Later scenarios

Kernel: 6.12.42-atmark

## Results

| Scenario | Verdict | Detail |
|---|---|---|
| video-ui | PASS | NV12 layer on overlay plane 82 under an ARGB UI layer, committed for real and shown |
| priority-hold | PASS | the priority layer stayed on plane 80 while the application layers changed |
| producer-crash | not measured | the producer was not killed in this session |

These are WP0 scenarios beyond the M1 conditions; they do not change docs/m1-imx95-report.md.
EOF
}

# run CASE WANT_RC PATTERN: checker on $root/CASE. PATTERN empty = no output.
run() {
    out=$(sh "$script" "$root/$1" 2>&1); rc=$?
    if [ "$rc" -ne "$2" ]; then echo "FAIL $1: rc=$rc want $2: $out"; fail=1; return; fi
    if [ -z "$3" ]; then
        if [ -z "$out" ]; then echo "ok   $1"
        else echo "FAIL $1: unexpected output: $out"; fail=1; fi
    elif printf '%s\n' "$out" | grep -qF -- "$3"; then echo "ok   $1"
    else echo "FAIL $1: no match for '$3': $out"; fail=1; fi
}

# ---- good pages and no pages -----------------------------------------------
mkdir -p "$root/nopages/docs/observed"
run nopages 0 ''
mkdir -p "$root/nodocs"
run nodocs 0 ''

newcase good-bcm bcm2712-wp0-later-2026-11-29; bcm "$(ppath good-bcm bcm2712-wp0-later-2026-11-29)"
run good-bcm 0 ''
newcase good-imx imx95-wp0-later-2026-11-29; imx "$(ppath good-imx imx95-wp0-later-2026-11-29)"
run good-imx 0 ''   # "beyond the M1 conditions" and the m1-report link are not claims

# a real leap day is accepted
newcase leap bcm2712-wp0-later-2028-02-29; bcm "$(ppath leap bcm2712-wp0-later-2028-02-29)"
run leap 0 ''

# an empty log directory still counts as present (contents are not checked)
newcase emptydir bcm2712-wp0-later-2026-11-29; bcm "$(ppath emptydir bcm2712-wp0-later-2026-11-29)"
run emptydir 0 ''

# a kernel version recorded in a table row, not a Kernel: line
p=$(ppath kerneltab bcm2712-wp0-later-2026-11-29); newcase kerneltab bcm2712-wp0-later-2026-11-29
{ grep -v '^Kernel:' < "$(ppath good-bcm bcm2712-wp0-later-2026-11-29)"
  echo '| Kernel, card | 6.18.50+rpt-rpi-2712; card1 = vc4 | observed 2026-11-29 |'; } > "$p"
run kerneltab 0 ''

# ---- file name and log directory -------------------------------------------
newcase feb30 bcm2712-wp0-later-2026-02-30; bcm "$(ppath feb30 bcm2712-wp0-later-2026-02-30)"
run feb30 1 'invalid date 2026-02-30'
newcase month13 imx95-wp0-later-2026-13-01; imx "$(ppath month13 imx95-wp0-later-2026-13-01)"
run month13 1 'invalid date 2026-13-01'
newcase feb29nonleap bcm2712-wp0-later-2026-02-29; bcm "$(ppath feb29nonleap bcm2712-wp0-later-2026-02-29)"
run feb29nonleap 1 'invalid date 2026-02-29'
newcase oldyear bcm2712-wp0-later-1969-01-01; bcm "$(ppath oldyear bcm2712-wp0-later-1969-01-01)"
run oldyear 1 'invalid date 1969-01-01'

mkdir -p "$root/nodate/docs/observed"
bcm "$(ppath nodate bcm2712-wp0-later-recheck)"; rm -rf "$root/nodate/docs/observed/bcm2712-wp0-later-recheck"
run nodate 1 'no YYYY-MM-DD date in the file name'

mkdir -p "$root/nologdir/docs/observed"
bcm "$(ppath nologdir bcm2712-wp0-later-2026-11-29)"
run nologdir 1 'missing log directory'

newcase dirfile imx95-wp0-later-2026-11-29; rm -rf "$root/dirfile/docs/observed/imx95-wp0-later-2026-11-29"
imx "$(ppath dirfile imx95-wp0-later-2026-11-29)"
echo placeholder > "$root/dirfile/docs/observed/imx95-wp0-later-2026-11-29"
run dirfile 1 'exists but is not a directory'

# ---- result rows ------------------------------------------------------------
p=$(ppath missrow bcm2712-wp0-later-2026-11-29); newcase missrow bcm2712-wp0-later-2026-11-29
grep -v '^| producer-crash |' < "$(ppath good-bcm bcm2712-wp0-later-2026-11-29)" > "$p"
run missrow 1 'no result row for scenario producer-crash'

p=$(ppath badverdict bcm2712-wp0-later-2026-11-29); newcase badverdict bcm2712-wp0-later-2026-11-29
sed 's/^| video-ui | PASS |/| video-ui | MAYBE |/' < "$(ppath good-bcm bcm2712-wp0-later-2026-11-29)" > "$p"
run badverdict 1 'verdict "MAYBE" is not PASS, FAIL, BLOCKED, SKIPPED or not measured'

p=$(ppath nmnoreason bcm2712-wp0-later-2026-11-29); newcase nmnoreason bcm2712-wp0-later-2026-11-29
{ grep -v '^| priority-hold |' < "$(ppath good-bcm bcm2712-wp0-later-2026-11-29)"
  echo '| priority-hold | not measured |  |'; } > "$p"
run nmnoreason 1 'priority-hold: "not measured" needs a reason'

p=$(ppath blockednoreason bcm2712-wp0-later-2026-11-29); newcase blockednoreason bcm2712-wp0-later-2026-11-29
{ grep -v '^| producer-crash |' < "$(ppath good-bcm bcm2712-wp0-later-2026-11-29)"
  echo '| producer-crash | BLOCKED |'; } > "$p"
run blockednoreason 1 'producer-crash: "BLOCKED" needs a reason'

p=$(ppath duprow bcm2712-wp0-later-2026-11-29); newcase duprow bcm2712-wp0-later-2026-11-29
{ cat "$(ppath good-bcm bcm2712-wp0-later-2026-11-29)"
  echo '| producer-crash | PASS | second row'; } > "$p"
run duprow 1 'duplicate result row for scenario producer-crash'

p=$(ppath typorow bcm2712-wp0-later-2026-11-29); newcase typorow bcm2712-wp0-later-2026-11-29
{ grep -v '^| producer-crash |' < "$(ppath good-bcm bcm2712-wp0-later-2026-11-29)"
  echo '| producer-crash-retry | PASS | row with a trailing word'; } > "$p"
run typorow 1 'unknown scenario row'

# ---- kernel, disclaimer, M1 wording ----------------------------------------
p=$(ppath nokernel bcm2712-wp0-later-2026-11-29); newcase nokernel bcm2712-wp0-later-2026-11-29
grep -v '^Kernel:' < "$(ppath good-bcm bcm2712-wp0-later-2026-11-29)" > "$p"
run nokernel 1 'no kernel version recorded'

p=$(ppath kerneldigits bcm2712-wp0-later-2026-11-29); newcase kerneldigits bcm2712-wp0-later-2026-11-29
sed 's/^Kernel: .*/Kernel: none/' < "$(ppath good-bcm bcm2712-wp0-later-2026-11-29)" > "$p"
run kerneldigits 1 'no kernel version recorded'

p=$(ppath nodisclaimer bcm2712-wp0-later-2026-11-29); newcase nodisclaimer bcm2712-wp0-later-2026-11-29
grep -v 'portability evidence' < "$(ppath good-bcm bcm2712-wp0-later-2026-11-29)" > "$p"
run nodisclaimer 1 'missing disclaimer'

p=$(ppath splitdisclaimer bcm2712-wp0-later-2026-11-29); newcase splitdisclaimer bcm2712-wp0-later-2026-11-29
sed 's/^These runs.*$/These runs are portability evidence.\
They count toward no milestone./' < "$(ppath good-bcm bcm2712-wp0-later-2026-11-29)" > "$p"
run splitdisclaimer 1 'missing disclaimer'

p=$(ppath m1verdict imx95-wp0-later-2026-11-29); newcase m1verdict imx95-wp0-later-2026-11-29
cp "$(ppath good-imx imx95-wp0-later-2026-11-29)" "$p"
echo 'Overall M1 verdict: passed.' >> "$p"
run m1verdict 1 'forbidden M1 wording'

p=$(ppath m1passed imx95-wp0-later-2026-11-29); newcase m1passed imx95-wp0-later-2026-11-29
cp "$(ppath good-imx imx95-wp0-later-2026-11-29)" "$p"; echo 'M1 passed on this board.' >> "$p"
run m1passed 1 'forbidden M1 wording'

p=$(ppath m1condition bcm2712-wp0-later-2026-11-29); newcase m1condition bcm2712-wp0-later-2026-11-29
cp "$(ppath good-bcm bcm2712-wp0-later-2026-11-29)" "$p"
echo 'It records the M1 condition met.' >> "$p"
run m1condition 1 'forbidden M1 wording'   # forbidden on BCM2712 pages too

p=$(ppath m1were imx95-wp0-later-2026-11-29); newcase m1were imx95-wp0-later-2026-11-29
cp "$(ppath good-imx imx95-wp0-later-2026-11-29)" "$p"
echo 'The M1 conditions were met by this run.' >> "$p"
run m1were 1 'forbidden M1 wording'

# ---- several pages in one run ----------------------------------------------
newcase mixed bcm2712-wp0-later-2026-11-27
bcm "$(ppath mixed bcm2712-wp0-later-2026-11-27)"
mkdir -p "$root/mixed/docs/observed"                 # no log dir for this page
imx "$(ppath mixed imx95-wp0-later-2026-11-28)"
out=$(sh "$script" "$root/mixed" 2>&1); rc=$?
if [ "$rc" -eq 1 ] && printf '%s\n' "$out" | grep -qF 'imx95-wp0-later-2026-11-28.md' &&
    ! printf '%s\n' "$out" | grep -qF 'bcm2712-wp0-later-2026-11-27'; then
    echo "ok   mixed"
else
    echo "FAIL mixed: rc=$rc: $out"; fail=1
fi

# empty page: rows, kernel and disclaimer findings, exit 1
newcase emptypage bcm2712-wp0-later-2026-11-29
: > "$(ppath emptypage bcm2712-wp0-later-2026-11-29)"
run emptypage 1 'no result row for scenario video-ui'

# ---- usage -----------------------------------------------------------------
sh "$script" "$root/good-bcm" "$root/good-imx" >/dev/null 2>&1
if [ $? -eq 2 ]; then echo "ok   usage two args"; else echo "FAIL usage two args"; fail=1; fi
sh "$script" "$root/no-such-root" >/dev/null 2>&1
if [ $? -eq 2 ]; then echo "ok   usage bad root"; else echo "FAIL usage bad root"; fail=1; fi

exit "$fail"
