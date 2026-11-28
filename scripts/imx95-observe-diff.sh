#!/bin/sh
# imx95-observe-diff.sh BEFORE AFTER
# Compare two i.MX95 observation snapshots section by section. Host only.
# See imx95-observe-diff-README.md.
usage() {
    echo "usage: imx95-observe-diff.sh BEFORE AFTER" >&2
    echo "  exit 0: all compared sections same; 1: one differs; 2: usage/unreadable" >&2
}
if [ $# -ne 2 ]; then usage; exit 2; fi
for f in "$1" "$2"; do
    if [ ! -f "$f" ] || [ ! -r "$f" ]; then
        echo "imx95-observe-diff: cannot read $f" >&2
        usage
        exit 2
    fi
done
base=${TMPDIR:-/tmp}
work=$(mktemp -d "$base/obsdiff.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM

# split FILE DIR: write DIR/<class> for remoteproc, devicetree, scmi, weston.
# A section starts at a line beginning with '### ' or '--- '. Its class comes
# from the header text; sections of no class (date, uname, clk, ...) are dropped.
# Filter: a leading dmesg time stamp '[ 12.345678] ' is removed from each line.
split() {
    awk -v dir="$2" '
    function classify(h,   l) {
        l = tolower(h)
        if (l ~ /weston/) return "weston"
        if (l ~ /dmesg|scmi|lmm|sysfs/) return "scmi"
        if (l ~ /remoteproc/) return "remoteproc"
        if (l ~ /device.tree|selected nodes|panel|ldb|lvds|reserved/) return "devicetree"
        return ""
    }
    { sub(/\r$/, "") }
    /^(### |--- )/ {
        h = substr($0, 5)
        cls = classify(h)
        if (cls == "weston") {
            # the state is often in the header: keep it, minus the marker words
            t = h
            sub(/^\([^)]*\) /, "", t)
            sub(/^weston-(start|end)/, "weston", t)
            sub(/^systemctl weston/, "weston", t)
            print t >> (dir "/weston")
        }
        next
    }
    cls != "" {
        line = $0
        sub(/^\[ *[0-9]+\.[0-9]+\] /, "", line)
        print line >> (dir "/" cls)
    }
    ' "$1"
}

mkdir "$work/a" "$work/b" || exit 2
for c in remoteproc devicetree scmi weston; do : > "$work/a/$c"; : > "$work/b/$c"; done
split "$1" "$work/a"
split "$2" "$work/b"

rc=0
for c in remoteproc devicetree scmi weston; do
    if diff -u "$work/a/$c" "$work/b/$c" > "$work/d" 2>&1; then
        echo "OBSDIFF: same $c"
    else
        echo "OBSDIFF: changed $c"
        sed -e "1s|.*|--- before $c|" -e "2s|.*|+++ after $c|" "$work/d"
        rc=1
    fi
done
exit $rc
