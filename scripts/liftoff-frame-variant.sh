#!/bin/bash
# liftoff-frame-variant.sh: write an opt-in copy of a liftoff-crosscheck frame file.
# See liftoff-frame-variant-README.md. Reads IN, writes OUT, touches nothing else.
set -u

usage() {
    echo "usage: ${0##*/} [--comp [--comp-modifier 0xHEX]] [--modeset] [--edge strict|clip|accept] [--blend premul] IN.xcheck OUT.xcheck" >&2
    exit 2
}
die() { echo "${0##*/}: $*" >&2; exit 2; }

comp=0 modeset=0 edge= blend= cmod=
while [ $# -gt 0 ]; do
    case $1 in
    --comp) comp=1 ;;
    --comp-modifier)
        [ $# -ge 2 ] || usage
        cmod=$2
        [[ $cmod =~ ^0x[0-9a-fA-F]{1,16}$ ]] || die "bad --comp-modifier '$cmod' (want 0x and 1-16 hex digits)"
        shift
        ;;
    --modeset) modeset=1 ;;
    --edge)
        [ $# -ge 2 ] || usage
        edge=$2
        case $edge in strict | clip | accept) ;; *) die "bad --edge '$edge' (want strict, clip or accept)" ;; esac
        shift
        ;;
    --blend)
        [ $# -ge 2 ] || usage
        blend=$2
        case $blend in premul) ;; *) die "bad --blend '$blend' (want premul)" ;; esac
        shift
        ;;
    -h | --help) usage ;;
    --) shift; break ;;
    -*) die "unknown option $1" ;;
    *) break ;;
    esac
    shift
done
[ $# -eq 2 ] || usage
in=$1 out=$2
[ -z "$cmod" ] || [ "$comp" = 1 ] || die "--comp-modifier needs --comp"
[ $((comp + modeset)) -gt 0 ] || [ -n "$edge" ] || [ -n "$blend" ] || die "no variant asked for (--comp, --modeset, --edge or --blend)"
case $in in *.xcheck) ;; *) die "input must be a .xcheck file: $in" ;; esac
case $out in *.xcheck) ;; *) die "output must be a .xcheck file: $out" ;; esac
[ -f "$in" ] || die "no such input file: $in"
if [ -e "$out" ] && [ "$in" -ef "$out" ]; then die "OUT is the same file as IN"; fi
[ "$in" != "$out" ] || die "OUT is the same file as IN"

grep -q '^origin\([[:space:]]\|$\)' "$in" || die "input has no origin line: $in"
if [ "$comp" = 1 ] && grep -q '^liftoff-composition-layer\([[:space:]]\|$\)' "$in"; then
    die "input already has liftoff-composition-layer"
fi
if [ -n "$cmod" ] && grep -q '^liftoff-composition-modifier\([[:space:]]\|$\)' "$in"; then
    die "input already has liftoff-composition-modifier"
fi
if [ "$modeset" = 1 ] && grep -q '^liftoff-modeset\([[:space:]]\|$\)' "$in"; then
    die "input already has liftoff-modeset"
fi
if [ -n "$edge" ] && ! grep -q '^profile[[:space:]]' "$in"; then
    die "--edge needs a profile line in the input"
fi

if [ -n "$blend" ] && ! grep -q '^[[:space:]]*layer[[:space:]].*[[:space:]]blend=' "$in"; then
    die "--blend needs layer lines with blend= in the input"
fi

variant=
[ "$comp" = 1 ] && variant="$variant liftoff-composition-layer on;"
[ -n "$cmod" ] && variant="$variant liftoff-composition-modifier $cmod;"
[ "$modeset" = 1 ] && variant="$variant liftoff-modeset on;"
[ -n "$edge" ] && variant="$variant profile edge=$edge;"
[ -n "$blend" ] && variant="$variant layer blend=$blend on every layer;"
variant=${variant%;}

tmp=$(mktemp "${out}.XXXXXX") || die "cannot write $out"
awk -v comp="$comp" -v modeset="$modeset" -v edge="$edge" -v blend="$blend" -v cmod="$cmod" -v variant="$variant" '
/^origin([ \t]|$)/ && !done {
    print
    print "# Variant copy (liftoff-frame-variant.sh):" variant ". Frames and topology unchanged."
    if (comp) print "liftoff-composition-layer on"
    if (cmod != "") print "liftoff-composition-modifier " cmod
    if (modeset) print "liftoff-modeset on"
    done = 1
    next
}
edge != "" && /^profile[ \t]/ && !pdone {
    n = split($0, f, /[ \t]+/)
    line = ""
    for (i = 1; i <= n; i++) if (f[i] != "" && f[i] !~ /^edge=/) line = line (line == "" ? "" : " ") f[i]
    print line " edge=" edge
    pdone = 1
    next
}
blend != "" && /^[ \t]*layer[ \t]/ {
    n = split($0, f, /[ \t]+/)
    out = ""
    for (i = 1; i <= n; i++) {
        if (f[i] == "") continue
        if (f[i] ~ /^blend=/) f[i] = "blend=" blend
        out = out (out == "" ? "" : " ") f[i]
    }
    match($0, /^[ \t]*/)
    print substr($0, 1, RLENGTH) out
    next
}
{ print }
' "$in" >"$tmp" && mv "$tmp" "$out" || { rm -f "$tmp"; die "write failed"; }
