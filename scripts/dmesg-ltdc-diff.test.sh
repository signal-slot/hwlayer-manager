#!/bin/sh
# Host test for dmesg-ltdc-diff.py with fixtures in testdata/dmesg-ltdc-diff.
# Run: sh scripts/dmesg-ltdc-diff.test.sh
here=$(cd "$(dirname "$0")" && pwd)
tool=$here/dmesg-ltdc-diff.py
fx=$here/testdata/dmesg-ltdc-diff
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
py() { python3 -I "$tool" "$@"; }

# check NAME BEFORE AFTER EXPECTED-LTDC-LINE VERDICT [ALIGN]
check() {
    out=$(py "$fx/$2" "$fx/$3" 2>&1)
    echo "$out" | grep -qx "$4" || { bad "$1 counts"; echo "$out"; return; }
    echo "$out" | tail -n 1 | grep -qx "VERDICT $5" || { bad "$1 verdict"; return; }
    [ -z "${6:-}" ] || echo "$out" | grep -qx "$6" || { bad "$1 align"; echo "$out"; return; }
    ok "$1"
}
check none before.txt after_none.txt \
    'LTDC transfer_error=0 fifo_rotation=0 fifo_underrun=0 other_drm_warn=0 new_lines=1' none 'ALIGN overlap=3 wrapped=no'
check transfer before.txt after_transfer.txt \
    'LTDC transfer_error=1 fifo_rotation=0 fifo_underrun=0 other_drm_warn=0 new_lines=2' seen
check rotation before.txt after_rotation.txt \
    'LTDC transfer_error=0 fifo_rotation=1 fifo_underrun=0 other_drm_warn=0 new_lines=1' seen
check underrun before.txt after_underrun.txt \
    'LTDC transfer_error=0 fifo_rotation=0 fifo_underrun=2 other_drm_warn=0 new_lines=2' seen
check other before.txt after_other.txt \
    'LTDC transfer_error=0 fifo_rotation=0 fifo_underrun=0 other_drm_warn=1 new_lines=1' none
check wrapped before.txt after_wrapped.txt \
    'LTDC transfer_error=0 fifo_rotation=0 fifo_underrun=1 other_drm_warn=0 new_lines=2' seen 'ALIGN overlap=1 wrapped=yes'
check crlf before_crlf.txt after_crlf.txt \
    'LTDC transfer_error=1 fifo_rotation=0 fifo_underrun=0 other_drm_warn=0 new_lines=1' seen 'ALIGN overlap=3 wrapped=no'
check crlf-vs-lf before.txt after_crlf.txt \
    'LTDC transfer_error=1 fifo_rotation=0 fifo_underrun=0 other_drm_warn=0 new_lines=1' seen
check dup-line before_dup.txt after_dup.txt \
    'LTDC transfer_error=0 fifo_rotation=1 fifo_underrun=0 other_drm_warn=0 new_lines=1' seen

# ALIGN line: three lines overlap.
out=$(py "$fx/before.txt" "$fx/after_underrun.txt" 2>&1 | head -n 1)
[ "$out" = "ALIGN overlap=3 wrapped=no" ] && ok "align line" || bad "align line: $out"

# --list redacts (a MAC in a new line) and keeps VERDICT last.
printf '[    1.0] a\n' > "${TMPDIR:-.}/dl-b.$$"
# The MAC is built here from two pieces so this file stays clean.
oui=00:11:22
printf '[    1.0] a\n[    2.0] link %s:33:44:55 ltdc fifo rotation error\n' "$oui" > "${TMPDIR:-.}/dl-a.$$"
out=$(py --list "${TMPDIR:-.}/dl-b.$$" "${TMPDIR:-.}/dl-a.$$" 2>&1)
rm -f "${TMPDIR:-.}/dl-b.$$" "${TMPDIR:-.}/dl-a.$$"
echo "$out" | grep -q '^NEW .*<mac>' && ok "list redacts" || { bad "list redacts"; echo "$out"; }
echo "$out" | grep -q '00:11:22' && bad "mac leaked"
[ "$(echo "$out" | tail -n 1)" = "VERDICT seen" ] && ok "verdict last" || bad "verdict last"

py "$fx/before.txt" /nonexistent >/dev/null 2>&1
[ $? -eq 2 ] && ok "missing file is exit 2" || bad "missing file"
py >/dev/null 2>&1
[ $? -eq 2 ] && ok "usage is exit 2" || bad "usage"
exit $fail
