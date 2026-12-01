#!/bin/sh
# Host test for lcdif-probe-report.py. Run: sh scripts/lcdif-probe-report.test.sh
here=$(cd "$(dirname "$0")" && pwd)
tool=$here/lcdif-probe-report.py
d=$here/testdata/lcdif-probe-report
out=$(mktemp "${TMPDIR:-/tmp}/lpr.XXXXXX") || exit 2
trap 'rm -f "$out"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
has() { grep -qF -- "$2" "$out" && ok "$1" || bad "$1"; }

python3 -I "$tool" --date 2026-12-02 --expect "$d/expect.py" "$d/full.txt" "$d/partial.txt" > "$out" || bad "exit 0"
has "accepted cell" "| full.txt | format=RG16 | addfb=ok commit=ok (observed 2026-12-02) | addfb=ok commit=ok | match |"
has "refused with errno differs" "| full.txt | format=XB24 | addfb=ok commit=EINVAL (observed 2026-12-02) | addfb=ok commit=ok | differs |"
has "addfb refusal" "addfb=EINVAL commit=skipped (observed 2026-12-02)"
has "pitch result" "| pitch=7808 commit=EINVAL (observed 2026-12-02) | commit=EINVAL | match |"
has "pitch row" "| step=wide testonly=0 allow_modeset=0 |"
has "alpha match" "| full.txt | format=AR24 | commit=ok seconds=5 (observed 2026-12-02) | commit=ok | match |"
has "alpha fb refusal" "commit=skipped fb=EINVAL"
has "no expectation row" "| no expectation |"
has "missing mode" "| partial.txt | - | no pitch results in this run (observed 2026-12-02: not run) | - | missing |"
has "unparsed garbage" "line 15: \`this line is garbage\`"
has "unparsed malformed RESULT" "RESULT testonly format=XR15"
has "run context" "VERDICT lcdif_probe: DONE"
grep -c '^### ' "$out" | grep -qx 5 && ok "sections" || bad "sections"

python3 -I "$tool" --date 2026-12-02 --expect "$d/expect.py" --strict "$d/full.txt" > /dev/null
[ $? -eq 1 ] && ok "strict exit 1" || bad "strict exit"
python3 -I "$tool" --date 2026-13-02 "$d/full.txt" > /dev/null 2>&1
[ $? -eq 2 ] && ok "bad date exit 2" || bad "bad date"
python3 -I "$tool" --date 2026-12-02 "$d/nope.txt" > /dev/null 2>&1
[ $? -eq 2 ] && ok "missing file exit 2" || bad "missing file"
python3 -I "$tool" --date 2026-12-02 --expect "$d/none.py" "$d/partial.txt" > "$out"
has "absent expectation file noted" "No expectation available"
exit $fail
