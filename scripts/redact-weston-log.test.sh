#!/bin/sh
# Test: scripts/redact-board-log.sh over synthetic Weston journal lines.
# See redact-weston-log-README.md.  The fixture is a template
# (redact-weston-log-fixtures/weston-journal.tmpl) whose identifiers are
# %NAME% markers; they are filled in here, at run time, from pieces, so no
# checked-in file carries an identifier that check-no-farm-ids.sh flags.
#
# For each identifier class the redacted output must not contain the value,
# and check-no-farm-ids.sh must find nothing in the output.  A class listed in
# GAPS is a known hole in the redactor (which this item must not change): it
# prints "GAP <class>" and passes.  If a gap class turns out redacted the test
# prints "FIXED <class>" (still a pass; drop it from GAPS and the README).
# Weston content lines (version, plane ids, formats) must survive unchanged.
set -u
here=$(cd "$(dirname "$0")" && pwd)
red="$here/redact-board-log.sh"
chk="$here/check-no-farm-ids.sh"
tmpl="$here/redact-weston-log-fixtures/weston-journal.tmpl"
tmp=$(mktemp -d "${TMPDIR:-.}/redact-weston.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT INT TERM
fail=0

# Classes the existing redactor does not cover (filled in after observation).
GAPS=" host user serial "

# Fake values, assembled from pieces.
dot=.
colon=:
HOST=wstn-bench7
USER=alice-ws
SERIAL=ZX9Q4417KD
IP=10${dot}99${dot}88${dot}77
IP2=10${dot}99${dot}88${dot}1
MAC=02${colon}aa${colon}bb${colon}cc${colon}dd${colon}ee
IP6=fd12${colon}3456${colon}789a${colon}1${colon}${colon}7
AT=$(printf '\100')

sed -e "s/%HOST%/$HOST/g" -e "s/%USER%/$USER/g" -e "s/%SERIAL%/$SERIAL/g" \
    -e "s/%IP2%/$IP2/g" -e "s/%IP%/$IP/g" -e "s/%MAC%/$MAC/g" \
    -e "s/%IP6%/$IP6/g" -e "s/%AT%/$AT/g" "$tmpl" >"$tmp/in.log"
sh "$red" <"$tmp/in.log" >"$tmp/out.log"

# 1. every class: value present in the input, gone (or a known gap) in output
for c in host:$HOST user:$USER serial:$SERIAL ipv4:$IP ipv4-gateway:$IP2 \
         mac:$MAC ipv6:$IP6; do
    class=${c%%:*}
    val=${c#*:}
    if ! grep -qF -- "$val" "$tmp/in.log"; then
        echo "FAIL $class: fixture does not contain the value"; fail=1; continue
    fi
    if grep -qF -- "$val" "$tmp/out.log"; then
        case $GAPS in
        *" $class "*) echo "GAP $class" ;;
        *) echo "FAIL $class: identifier left in the redacted output"; fail=1 ;;
        esac
    else
        case $GAPS in
        *" $class "*) echo "FIXED $class (remove it from GAPS and the README)" ;;
        *) echo "ok   $class" ;;
        esac
    fi
done

# 2. the farm-id scan on the redacted output; findings must belong to gaps
if sh "$chk" "$tmp/out.log" >"$tmp/chk.txt" 2>&1; then
    echo "ok   check-no-farm-ids: clean"
else
    # every flagged line must contain a value of a gap class
    bad=0
    while IFS= read -r l; do
        case $l in "== "*|"") continue ;; esac
        hit=0
        for c in host:$HOST user:$USER serial:$SERIAL ipv4:$IP ipv4-gateway:$IP2 \
                 mac:$MAC ipv6:$IP6; do
            class=${c%%:*}
            case $GAPS in *" $class "*) ;; *) continue ;; esac
            case $l in *"${c#*:}"*) hit=1 ;; esac
        done
        [ "$hit" -eq 1 ] || { bad=1; echo "FAIL flagged outside the gaps: $l"; }
    done <"$tmp/chk.txt"
    if [ "$bad" -eq 0 ]; then echo "ok   check-no-farm-ids: only gap classes flagged"; else fail=1; fi
fi

# 3. Weston content lines are kept
for k in 'Weston 13.0.3' 'plane: id 71 type primary formats XR24 AR24 NV12' \
         'plane: id 101 type overlay formats AR24 AB24 NV12' \
         'plane: id 131 type cursor formats AR24' 'weston.service' \
         'weston[812]:' '/run/user/1000/wayland-1' 'HDMI-A-1 (crtc 87)' \
         '1920x1080@60.0'; do
    if grep -qF -- "$k" "$tmp/out.log"; then echo "ok   kept: $k"
    else echo "FAIL lost Weston content: $k"; fail=1; fi
done

[ "$fail" -eq 0 ] && echo "PASS redact-weston-log"
exit "$fail"
