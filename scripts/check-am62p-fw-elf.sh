#!/bin/sh
# Host check of a built AM62P MCU R5F firmware ELF before it is installed
# through the remoteproc route.  No board, no Zephyr SDK needed: only a readelf.
#
# Usage: check-am62p-fw-elf.sh ELF [--region START:SIZE]...
#   ELF            built Zephyr ELF (tests/board/am62p_r5f, see
#                  docs/board-test-am62p-r5f.md)
#   --region R     address range (hex with 0x, or decimal) every PT_LOAD
#                  segment must lie in; repeatable.  There are no defaults:
#                  the carve-outs come from docs/am62p-dt-source.md and
#                  docs/am62p-r5f-remoteproc-source.md, which the caller reads.
#                  Without --region the segment check is reported as not done.
#
# Checks (one output line each): ELF32, little-endian, ARM, type EXEC;
# .resource_table section; a trace entry (RSC_TRACE, type 2) in it, which is
# the console the board run reads; every PT_LOAD inside a --region; the trace entry's da/len (printed as hex
# and decimal) non-empty and wholly inside one --region.
# Last line: PASS, FAIL: <reason> or SKIP: <reason> (no readelf found).
# Exit: 0 PASS or SKIP, 1 FAIL, 2 usage error.
#
# Resource table layout (Linux Documentation/staging/remoteproc.rst and
# include/linux/remoteproc.h; Zephyr samples/subsys/ipc/openamp resource_table.h
# and the OpenAMP header it includes), all fields little-endian u32:
#   struct resource_table { u32 ver; u32 num; u32 reserved[2]; u32 offset[num]; }
# followed by entries; offset[i] is the byte offset of entry i from the table
# start, and each entry begins with u32 type:
#   RSC_CARVEOUT 0, RSC_DEVMEM 1, RSC_TRACE 2, RSC_VDEV 3.
# A trace entry is { u32 type; u32 da; u32 len; u32 reserved; u8 name[32]; }.
# remoteproc loads segments at p_paddr (rproc_elf_load_segments), so the
# region check uses p_paddr and p_memsz.
#
# Environment: CHECK_FW_ELF_READELF names the readelf to use (SKIP if it is
# not executable); otherwise readelf, arm-zephyr-eabi-readelf, llvm-readelf.
LC_ALL=C
export LC_ALL

usage() { echo "usage: $0 ELF [--region START:SIZE]..." >&2; exit 2; }

elf=
regions=
while [ $# -gt 0 ]; do
    case $1 in
        --region) [ $# -ge 2 ] || usage; regions="$regions $2"; shift 2 ;;
        --region=*) regions="$regions ${1#--region=}"; shift ;;
        -h|--help) usage ;;
        -*) usage ;;
        *) [ -z "$elf" ] || usage; elf=$1; shift ;;
    esac
done
[ -n "$elf" ] || usage
for r in $regions; do
    case $r in
        *:*) ;;
        *) echo "bad --region '$r' (want START:SIZE)" >&2; exit 2 ;;
    esac
done

re=
if [ -n "${CHECK_FW_ELF_READELF:-}" ]; then
    [ -x "$CHECK_FW_ELF_READELF" ] && re=$CHECK_FW_ELF_READELF
else
    for t in readelf arm-zephyr-eabi-readelf llvm-readelf; do
        if command -v "$t" >/dev/null 2>&1; then re=$t; break; fi
    done
fi
if [ -z "$re" ]; then
    echo "SKIP: no readelf, arm-zephyr-eabi-readelf or llvm-readelf found"
    exit 0
fi
[ -f "$elf" ] || { echo "FAIL: not a file: $elf"; exit 1; }

fails=
fail() { fails="${fails:+$fails; }$1"; echo "FAIL: $1" | sed 's/^/check /'; }
ok() { echo "check ok: $1"; }

hdr=$("$re" -h "$elf" 2>/dev/null) || { echo "FAIL: not a readable ELF: $elf"; exit 1; }
field() { echo "$hdr" | sed -n "s/^ *$1: *//p" | head -n 1; }
class=$(field Class); data=$(field Data); type=$(field Type); mach=$(field Machine)

case $class in ELF32) ;; *) fail "class is '$class', want ELF32" ;; esac
case $data in *"little endian"*) ;; *) fail "data is '$data', want little endian" ;; esac
case $type in EXEC*) ;; *) fail "type is '$type', want EXEC" ;; esac
case $mach in ARM) ;; *) fail "machine is '$mach', want ARM" ;; esac
[ -z "$fails" ] && ok "ELF32 little-endian ARM EXEC"

# Section size of .resource_table (empty if absent).
rtsize=$("$re" -S -W "$elf" 2>/dev/null | awk '
    { l=$0; sub(/^[ \t]*\[[ 0-9]*\][ \t]*/, "", l); n=split(l, f, /[ \t]+/)
      if (f[1] == ".resource_table") { print "0x" f[5]; exit } }')
if [ -z "$rtsize" ]; then
    fail "no .resource_table section"
else
    ok ".resource_table section present (size $rtsize)"
    # Walk the table: print "traces=N" or "bad=<why>".
    res=$("$re" -x .resource_table "$elf" 2>/dev/null | awk -v size="$((rtsize))" '
        function hex(s,   i, v, c) { v=0; s=tolower(s)
            for (i=1;i<=length(s);i++) { c=index("0123456789abcdef", substr(s,i,1)); v=v*16+c-1 }
            return v }
        function le(s) { return hex(substr(s,7,2) substr(s,5,2) substr(s,3,2) substr(s,1,2)) }
        /^ *0x[0-9a-fA-F]+ / {
            for (i=2; i<=5 && got<size; i++) {
                if ($i !~ /^[0-9a-fA-F]+$/) break
                if (length($i) == 8 && got+4 <= size) { w[got/4]=le($i); got+=4 }
                else { got=size }   # partial trailing group: stop
            }
        }
        END {
            if (got < 16) { print "bad=table shorter than its 16-byte header"; exit }
            num=w[1]
            if (16+4*num > got) { print "bad=num=" num " offsets exceed section"; exit }
            t=0
            for (i=0;i<num;i++) { o=w[4+i]
                if (o%4 || o+4 > got) { print "bad=entry " i " offset " o " out of range"; exit }
                if (w[o/4] == 2) { if (!t && o+16 > got) { print "bad=trace entry " i " truncated"; exit }
                    if (!t) { da=w[o/4+1]; len=w[o/4+2] }; t++ } }
            print "traces=" t " ver=" w[0] " num=" num
            if (t) printf "trace=%d %d\n", da, len
        }')
    tr=$(echo "$res" | sed -n 's/^trace=//p')
    res=$(echo "$res" | sed '/^trace=/d')
    case $res in
        bad=*) fail "resource table malformed: ${res#bad=}" ;;
        traces=0*) fail "resource table has no trace entry (RSC_TRACE, type 2): $res" ;;
        traces=*) ok "resource table has trace entry ($res)" ;;
        *) fail "could not read .resource_table contents" ;;
    esac
fi

# PT_LOAD segments against the regions.
segs=$("$re" -l -W "$elf" 2>/dev/null | awk '$1 == "LOAD" { print $4, $6 }')
if [ -z "$segs" ]; then
    fail "no PT_LOAD segment"
elif [ -z "$regions" ]; then
    echo "check skipped: PT_LOAD segments not checked (no --region given)"
else
    segfail=$(echo "$segs" | awk -v regs="$regions" '
        function num(s,   i, v) { s=tolower(s); if (s !~ /^0x/) return s+0
            v=0; s=substr(s,3)
            for (i=1;i<=length(s);i++) v=v*16+index("0123456789abcdef", substr(s,i,1))-1
            return v }
        BEGIN { n=split(regs, r, " ")
            for (i=1;i<=n;i++) { split(r[i], p, ":"); rs[i]=num(p[1]); re_[i]=rs[i]+num(p[2]) } }
        { a=num($1); sz=num($2); if (sz == 0) next; inside=0
          for (i=1;i<=n;i++) if (a >= rs[i] && a+sz <= re_[i]) inside=1
          if (!inside) printf "%s%s+%s", (bad++ ? ", " : ""), $1, $2 }')
    if [ -n "$segfail" ]; then
        fail "PT_LOAD outside every --region: $segfail"
    else
        ok "all PT_LOAD segments inside a --region"
    fi
fi

# Trace buffer (da, len of the first trace entry) against the regions.
if [ -n "$tr" ]; then
    tda=${tr% *}; tlen=${tr#* }
    th=$(printf 'da=0x%x len=0x%x (da=%s len=%s)' "$tda" "$tlen" "$tda" "$tlen")
    if [ "$tlen" = 0 ]; then
        fail "trace buffer len is 0: $th"
    elif [ -z "$regions" ]; then
        echo "check skipped: trace buffer range not checked (no --region given): $th"
    else
        inr=$(awk -v regs="$regions" -v da="$tda" -v len="$tlen" '
            function num(s,   i, v) { s=tolower(s); if (s !~ /^0x/) return s+0
                v=0; s=substr(s,3)
                for (i=1;i<=length(s);i++) v=v*16+index("0123456789abcdef", substr(s,i,1))-1
                return v }
            BEGIN { n=split(regs, r, " "); ok=0
                for (i=1;i<=n;i++) { split(r[i], p, ":"); a=num(p[1])
                    if (da >= a && da+len <= a+num(p[2])) ok=1 }
                print ok }')
        if [ "$inr" = 1 ]; then
            ok "trace buffer inside a --region: $th"
        else
            fail "trace buffer outside every --region: $th"
        fi
    fi
fi

if [ -n "$fails" ]; then
    echo "FAIL: $fails"
    exit 1
fi
echo PASS
exit 0
