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
# The note under the title of a page whose raw files were removed from the
# repository (they stay in the git history).
removed_re='^> Note, [0-9]{4}-[0-9]{2}-[0-9]{2}: the raw logs, captures and pictures.* were removed from the repository'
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

    # raw directory, or the page's note that its raw files were removed from
    # the repository (the pages of 2026-12-21 and before)
    removed=
    if [ -d "$raw" ]; then res raw-dir "$base" ok
    elif grep -Eq "$removed_re" "$page"; then removed=1; res raw-dir "$base" ok
    else res raw-dir "$base" FAIL "missing directory $stem/ (and no note that the raw files were removed)"; fi

    # images: ](path.jpg|png) links, relative to the page
    imgs=$(sed -e 's/\r$//' "$page" | grep -o '](\([^)]*\)\.\(jpg\|jpeg\|png\|JPG\|PNG\))' | sed -e 's/^](//' -e 's/)$//')
    bad=
    nimg=0
    for img in $imgs; do
        nimg=$((nimg + 1))
        [ -f "$pdir/$img" ] || bad="$bad missing-image:$img"
    done
    if [ -z "$bad" ]; then res images-exist "$base" ok; else res images-exist "$base" FAIL "$bad"; fi

    # logs beside each image.  The logs are named after the run (step), while
    # a judged still may carry a shot suffix (NAME-2.jpg, NAME-1.jpg,
    # NAME-before.jpg, NAME-after-1-stale.jpg) and a run's log may carry its
    # own suffix (NAME-commit.txt, NAME-commit-camera-check.txt), so a file
    # matches on the step base: the image stem with trailing shot tokens (a
    # number, before, after, stale) stripped, the log file's base equal to it
    # or starting with it plus a dash.  A picture never stands alone: it needs
    # a <step>-camera-check.txt with a 'VERDICT: ' line and a tool log next to
    # it, or a camera-check output that names the picture itself (several
    # stills of one state judged in a single output, e.g. weston-camera-check).
    bad=
    for img in $imgs; do
        [ -f "$pdir/$img" ] || continue
        d=$(dirname "$pdir/$img")
        if [ "$(cd "$d" && pwd)" != "$(cd "$raw" 2>/dev/null && pwd)" ]; then
            bad="$bad not-in-raw-dir:$img"; continue
        fi
        n=${img##*/}; n=${n%.*}
        ib=${img##*/}
        b=$n
        while [ "$b" != "${b%-*}" ]; do
            t=${b##*-}
            case $t in
                *[!0-9]*)
                    case $t in
                        before | after | stale) ;;
                        *) break ;;
                    esac
                    ;;
            esac
            b=${b%-*}
        done
        cc=
        for c in "$d"/*-camera-check.txt; do
            [ -f "$c" ] || continue
            x=${c##*/}; x=${x%-camera-check.txt}
            case $x in
                "$b" | "$b"-*) cc=$c; break ;;
            esac
        done
        if [ -z "$cc" ]; then bad="$bad no-camera-check:$n"
        elif ! grep -q '^VERDICT: ' "$cc"; then bad="$bad no-VERDICT-in:${cc##*/}"; fi
        tl=
        for t in "$d"/*.txt; do
            [ -f "$t" ] || continue
            case $t in *-camera-check.txt) continue ;; esac
            x=${t##*/}; x=${x%.txt}
            case $x in
                "$b" | "$b"-*) tl=$t; break ;;
            esac
        done
        if [ -z "$tl" ]; then
            # no tool log of its own: the camera-check output must name this
            # picture (--- NAME.jpg), so the judgment is tied to it
            if [ -n "$cc" ] && grep -q -F -e "$ib" "$cc"; then
                tl=$cc
            else
                bad="$bad no-tool-log:$n-*.txt"
            fi
        fi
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

    # sections.  A heading may carry a section number ("## 7. Board state
    # afterwards") or text after the name ("## Rows for platform-capabilities
    # (RK3572)").
    bad=
    for s in 'Board state afterwards' 'Not measured, with reasons' 'Rows for platform-capabilities'; do
        sed -e 's/\r$//' "$page" |
            grep -Eqi "^[ ]*#+[ \t]+([0-9][0-9.]*[ \t]+)?$s([ \t(:#].*)?$" ||
            bad="$bad missing-section:'$s'"
    done
    if [ -z "$bad" ]; then res sections "$base" ok; else res sections "$base" FAIL "$bad"; fi

    # kernel log around the session kept in the raw directory: a file with
    # dmesg and before, and one with dmesg and after or new (the session's
    # own captures, e.g. 04-dmesg-before-drm-lines.txt and
    # 93-dmesg-session-new.txt).  A directory with no such named file keeps
    # the per-run captures instead: any *dmesg* file (each *-dmesg.txt
    # records the log's line count before the run, its last line and every
    # new line after it).
    bad=
    nb=0
    na=0
    ndm=0
    for t in "$raw"/*dmesg*; do
        [ -f "$t" ] || continue
        ndm=$((ndm + 1))
        b=${t##*/}
        case $b in
            *dmesg*before* | *before*dmesg*) nb=$((nb + 1)) ;;
        esac
        case $b in
            *dmesg*after* | *after*dmesg* | *dmesg*new* | *new*dmesg*) na=$((na + 1)) ;;
        esac
    done
    if [ -n "$removed" ]; then
        :
    elif [ $((nb + na)) -gt 0 ]; then
        [ "$nb" -gt 0 ] || bad="$bad no-dmesg-before"
        [ "$na" -gt 0 ] || bad="$bad no-dmesg-after"
    elif [ "$ndm" -eq 0 ]; then
        bad="no-dmesg"
    fi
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
