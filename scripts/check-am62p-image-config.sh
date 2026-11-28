#!/bin/sh
# Host check: the AM62P R5F board test's configuration provides the remoteproc
# route. Reads prj.conf, boards/*.conf and CMakeLists.txt of the app
# directory; builds nothing and does not read the showcase.
#
# usage: check-am62p-image-config.sh [APP_DIR]   (default tests/board/am62p_r5f)
#
# Items and the doc line each comes from:
#  CONFIG_OPENAMP_RSC_TABLE=y  resource table: "the remoteproc resource table"
#       docs/board-test-am62p-r5f.md:73; symbol named at
#       docs/am62p-zephyr-upstream-source.md:77 and :107
#  CONFIG_RAM_CONSOLE=y        trace entry: the resource table has a trace entry
#       when it is set (docs/am62p-zephyr-upstream-source.md:90, :148);
#       console read from the trace buffer (docs/board-test-am62p-r5f.md:78)
#  CONFIG_PRINTK=y             the writer that reaches the RAM console
#       (prj.conf comment; docs/board-test-am62p-r5f.md:73)
#  CONFIG_UART_CONSOLE=n       Linux keeps the UART, so the console is not the
#       UART (docs/board-test-am62p-r5f.md:78; prj.conf header comment)
#  DSS_SOURCE_BUILT            src/hw_am62p.c is in CMakeLists.txt's sources
#       and exists (docs/board-test-am62p-r5f.md:13, :72)
#  DSS_DRIVER_HEADER           src/hw_am62p.c includes mcui/am62p_dss.h, the
#       demo's DSS driver header (docs/board-test-am62p-r5f.md:13, :72)
# remoteproc-bringup.md is the showcase's file and is not read here.
#
# Output: "CONFIG PASS|FAIL <symbol>" per item, then a summary; exit 1 on FAIL.
app=$1
[ -n "$app" ] || app=tests/board/am62p_r5f
[ -d "$app" ] || { echo "no such app directory: $app" >&2; exit 2; }

confs="$app/prj.conf"
for f in "$app"/boards/*.conf "$app"/*.conf; do
  [ -f "$f" ] && [ "$f" != "$app/prj.conf" ] && confs="$confs $f"
done

# Value of a symbol; the last assignment wins.
kval() {
  v=
  for f in $confs; do
    [ -f "$f" ] || continue
    r=$(sed -n "s/^[[:space:]]*$1=\(.*\)[[:space:]]*\$/\1/p" "$f" | tail -n 1)
    [ -n "$r" ] && v=$r
  done
  printf '%s' "$v"
}

pass=0
fail=0
res() { # ok symbol
  if [ "$1" = 1 ]; then
    echo "CONFIG PASS $2"
    pass=$((pass + 1))
  else
    echo "CONFIG FAIL $2"
    fail=$((fail + 1))
  fi
}
kis() { if [ "$(kval "$1")" = "$2" ]; then echo 1; else echo 0; fi; }

res "$(kis CONFIG_OPENAMP_RSC_TABLE y)" CONFIG_OPENAMP_RSC_TABLE
res "$(kis CONFIG_RAM_CONSOLE y)" CONFIG_RAM_CONSOLE
res "$(kis CONFIG_PRINTK y)" CONFIG_PRINTK
if [ "$(kval CONFIG_UART_CONSOLE)" != y ]; then ok=1; else ok=0; fi
res $ok CONFIG_UART_CONSOLE

src=$app/src/hw_am62p.c
ok=0
if [ -f "$app/CMakeLists.txt" ] && [ -f "$src" ] &&
  grep -v '^[[:space:]]*#' "$app/CMakeLists.txt" | grep -q 'src/hw_am62p\.c'; then ok=1; fi
res $ok DSS_SOURCE_BUILT
ok=0
if [ -f "$src" ] &&
  grep -q '^[[:space:]]*#[[:space:]]*include[[:space:]]*[<"]mcui/am62p_dss\.h[>"]' "$src"; then ok=1; fi
res $ok DSS_DRIVER_HEADER

echo "SUMMARY pass=$pass fail=$fail"
[ "$fail" -eq 0 ]
