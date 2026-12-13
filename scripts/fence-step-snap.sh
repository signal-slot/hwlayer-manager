#!/bin/sh
# fence-step-snap.sh - take KVM stills on drm-harness `step` lines.
# Reads harness output on stdin, passes every line to stdout unchanged, and
# for each `step label=L ... t_ns=N` record whose label is in the list starts
# a background capture after a per-label delay: the snapshot command runs
# SHOTS times back to back and the last shot is kept as OUTDIR/SEQ-L.jpg
# (earlier KVM frames can be stale). One line per picture goes to
# OUTDIR/snaps.log. At EOF it waits for every capture still running.
# Usage: ... | sh scripts/fence-step-snap.sh [--baseline LABEL] [-l LABELS]
#            [-n SHOTS] OUTDIR
# See scripts/fence-step-snap-README.md.
#   HWL_SNAP_LABELS    "label=delay_s ..." (default below); -l overrides
#   PICTURE_SHOTS      shots per capture (default 2); -n overrides
#   HWL_KVM_SNAPSHOT   snapshot command (default: kvm-snapshot.sh beside
#                      this script); gets OUT.jpg as its only argument
# Exit: 0 normally, 2 usage. Never prints the KVM address or credentials: the
# snapshot command's own output is discarded.
here=$(cd "$(dirname "$0")" && pwd)
default_labels="fence-hold-start=1.5 fence-hold-signalled=1.5 fence-timeout-1-start=1.5 fence-timeout-2-start=1.5 implicit-hold-start=1.5 implicit-hold-signalled=1.5"
labels=${HWL_SNAP_LABELS:-$default_labels}
shots=${PICTURE_SHOTS:-2}
baseline=
usage() {
    echo "fence-step-snap: usage: fence-step-snap.sh [--baseline LABEL] [-l 'LABEL=DELAY ...'] [-n SHOTS] OUTDIR" >&2
    exit 2
}
while [ $# -gt 0 ]; do
    case $1 in
    --baseline) [ $# -ge 2 ] || usage; baseline=$2; shift 2 ;;
    -l) [ $# -ge 2 ] || usage; labels=$2; shift 2 ;;
    -n) [ $# -ge 2 ] || usage; shots=$2; shift 2 ;;
    -h | --help) usage ;;
    --) shift; break ;;
    -*) usage ;;
    *) break ;;
    esac
done
[ $# -eq 1 ] || usage
out=$1
case $shots in '' | 0* | *[!0-9]*) echo "fence-step-snap: shots must be a positive integer" >&2; exit 2 ;; esac
safe() { case $1 in '' | . | .. | *[!A-Za-z0-9._-]*) return 1 ;; esac; }
num() { case $1 in '' | . | *[!0-9.]* | *.*.*) return 1 ;; esac; }
[ -z "$baseline" ] || safe "$baseline" || { echo "fence-step-snap: bad baseline label" >&2; exit 2; }
for pair in $labels; do
    safe "${pair%%=*}" && num "${pair#*=}" && [ "${pair#*=}" != "$pair" ] ||
        { echo "fence-step-snap: bad label list entry (want LABEL=SECONDS)" >&2; exit 2; }
done
snap=${HWL_KVM_SNAPSHOT:-$here/kvm-snapshot.sh}
mkdir -p "$out" || { echo "fence-step-snap: cannot make $out" >&2; exit 2; }

now() {
    t=$(date +%s.%N 2>/dev/null)
    case $t in *[!0-9.]* | '') t=$(date +%s) ;; esac
    printf '%s' "$t"
}

# capture SEQ LABEL T_NS DELAY
capture() {
    cseq=$1 clabel=$2 ct=$3 cdelay=$4
    name=$cseq-$clabel
    [ "$cdelay" = 0 ] || sleep "$cdelay"
    started=$(now)
    n=1 rc=0
    while [ "$n" -lt "$shots" ]; do
        sh -c "$snap \"\$1\"" _ "$out/$name.shot.tmp" >/dev/null 2>&1
        rm -f "$out/$name.shot.tmp"
        n=$((n + 1))
    done
    sh -c "$snap \"\$1\"" _ "$out/$name.jpg" >/dev/null 2>&1 || rc=$?
    finished=$(now)
    file=$name.jpg
    if [ "$rc" -ne 0 ]; then
        rm -f "$out/$name.jpg"
        file=-
    fi
    printf 'label=%s t_ns=%s start=%s end=%s status=%s file=%s\n' \
        "$clabel" "$ct" "$started" "$finished" "$rc" "$file" >>"$out/snaps.log"
}

: >"$out/snaps.log" || exit 2
seq=0
last=0
if [ -n "$baseline" ]; then
    capture 000 "$baseline" - 0
fi
while :; do
    if IFS= read -r line; then
        printf '%s\n' "$line"
    elif [ -n "$line" ]; then
        printf '%s' "$line" # unterminated last line stays unterminated
        last=1
    else
        break
    fi
    case $line in
    "step label="*)
        l=${line#step label=}
        l=${l%% *}
        delay=
        for pair in $labels; do
            [ "${pair%%=*}" = "$l" ] && delay=${pair#*=}
        done
        [ -n "$delay" ] || continue
        tns=-
        case $line in *" t_ns="*)
            tns=${line##* t_ns=}
            tns=${tns%% *}
            case $tns in '' | *[!0-9]*) tns=- ;; esac
            ;;
        esac
        seq=$((seq + 1))
        capture "$(printf '%03d' "$seq")" "$l" "$tns" "$delay" &
        ;;
    esac
    [ "$last" -eq 0 ] || break
done
wait
exit 0
