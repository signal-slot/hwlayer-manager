#!/bin/sh
# Check dated VOP2 AFBC/cursor session pages docs/rk35{88,72}-vop2-afbc-cursor-<YYYY-MM-DD>.md
# and their raw directories docs/<same name>/. See check-vop2-afbc-cursor-page-README.md.
# Usage: sh scripts/check-vop2-afbc-cursor-page.sh [PAGE...]
# Output: one 'CHECK <rule> <page>: ok|FAIL [detail]' line per rule, then
# 'VERDICT PASS|FAIL'. Exit 0 pass, 1 fail, 2 usage.

here=$(cd "$(dirname "$0")" && pwd) || exit 2
case ${1:-} in -*) echo "usage: check-vop2-afbc-cursor-page.sh [PAGE...]" >&2; exit 2 ;; esac

if [ $# -eq 0 ]; then
    for f in "$here"/../docs/rk3588-vop2-afbc-cursor-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md \
        "$here"/../docs/rk3572-vop2-afbc-cursor-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md; do
        [ -f "$f" ] && set -- "$@" "$f"
    done
    if [ $# -eq 0 ]; then
        echo "check-vop2-afbc-cursor-page.sh: no rk3588/rk3572 vop2-afbc-cursor pages present, nothing to check"
        echo "VERDICT PASS"
        exit 0
    fi
fi
for f in "$@"; do
    [ -f "$f" ] && [ -r "$f" ] || { echo "check-vop2-afbc-cursor-page.sh: cannot read $f" >&2; exit 2; }
done

rc=0
res() { # rule page status [detail]
    if [ "$3" = ok ]; then echo "CHECK $1 $2: ok"
    else echo "CHECK $1 $2: FAIL $4"; rc=1; fi
}

for page in "$@"; do
    base=${page##*/}
    pdir=$(dirname "$page")
    stem=${base%.md}
    raw=$pdir/$stem

    case $base in
    rk3588-vop2-afbc-cursor-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md|rk3572-vop2-afbc-cursor-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md)
        res name "$base" ok ;;
    *) res name "$base" FAIL "file name is not rk35{88,72}-vop2-afbc-cursor-YYYY-MM-DD.md" ;;
    esac

    # raw directory
    if [ -d "$raw" ]; then res raw-dir "$base" ok; else res raw-dir "$base" FAIL "missing directory $stem/"; fi

    # images: ](path.jpg|png) links, relative to the page
    imgs=$(sed -e 's/\r$//' "$page" | grep -o '](\([^)]*\)\.\(jpg\|jpeg\|png\|JPG\|PNG\))' | sed -e 's/^](//' -e 's/)$//')
    bad=
    nimg=0
    for img in $imgs; do
        nimg=$((nimg + 1))
        [ -f "$pdir/$img" ] || bad="$bad missing-image:$img"
    done
    if [ -z "$bad" ]; then res images-exist "$base" ok; else res images-exist "$base" FAIL "$bad"; fi

    # logs beside each image
    bad=
    for img in $imgs; do
        [ -f "$pdir/$img" ] || continue
        d=$(dirname "$pdir/$img")
        if [ "$(cd "$d" && pwd)" != "$(cd "$raw" 2>/dev/null && pwd)" ]; then
            bad="$bad not-in-raw-dir:$img"; continue
        fi
        n=${img##*/}; n=${n%.*}
        cc=$d/$n-camera-check.txt
        if [ ! -f "$cc" ]; then bad="$bad no-camera-check:$n"
        elif ! grep -q '^VERDICT: ' "$cc"; then bad="$bad no-VERDICT-in:$n-camera-check.txt"; fi
        tl=
        for t in "$d/$n"-*.txt; do
            [ -f "$t" ] || continue
            case $t in *-camera-check.txt) continue ;; esac
            tl=$t
        done
        [ -n "$tl" ] || bad="$bad no-tool-log:$n-*.txt"
    done
    if [ -z "$bad" ]; then res image-logs "$base" ok; else res image-logs "$base" FAIL "$bad"; fi

    # tags on every table row except each table's header and separator rows
    out=$(awk '
    { sub(/\r$/, "") }
    /^[ ]*(```|~~~)/ { fence = !fence; intable = 0; next }
    fence { next }
    /^[ \t]*\|/ {
        first = !intable; intable = 1
        if (first) next
        if ($0 ~ /^[ \t|:-]+$/) next
        l = tolower($0)
        if (l !~ /observed|read from source|inferred|not measured/) printf " untagged-line-%d", NR
        next
    }
    { intable = 0 }' "$page")
    if [ -z "$out" ]; then res row-tags "$base" ok; else res row-tags "$base" FAIL "$out"; fi

    # sections
    bad=
    for s in 'Board state afterwards' 'Not measured, with reasons' 'Rows for platform-capabilities'; do
        sed -e 's/\r$//' "$page" | grep -Eqi "^[ ]*#+[ \t]+$s[ \t#]*$" || bad="$bad missing-section:'$s'"
    done
    if [ -z "$bad" ]; then res sections "$base" ok; else res sections "$base" FAIL "$bad"; fi

    # dmesg before/after
    bad=
    for w in before after; do
        found=
        for t in "$raw"/*dmesg*"$w"* "$raw"/*"$w"*dmesg*; do [ -f "$t" ] && found=1; done
        [ -n "$found" ] || bad="$bad no-dmesg-$w"
    done
    if [ -z "$bad" ]; then res dmesg "$base" ok; else res dmesg "$base" FAIL "$bad"; fi

    # secrets
    targets=$page
    [ -d "$raw" ] && targets="$page $raw"
    # shellcheck disable=SC2086
    sout=$(sh "$here/check-no-board-secrets.sh" $targets 2>&1); src=$?
    if [ $src -eq 0 ]; then res no-secrets "$base" ok
    else res no-secrets "$base" FAIL "check-no-board-secrets.sh rc=$src: $(printf '%s' "$sout" | head -3 | tr '\n' ';')"; fi
done

if [ $rc -eq 0 ]; then echo "VERDICT PASS"; else echo "VERDICT FAIL"; fi
exit $rc
