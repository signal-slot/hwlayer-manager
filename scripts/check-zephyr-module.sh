#!/bin/sh
# Host check of the Zephyr module files in zephyr/ (docs/m3-05-zephyr-module-design.md).
#
# Usage: sh scripts/check-zephyr-module.sh [--no-build] [module-root]
#
# Static checks (always):
#   1. zephyr/module.yml, CMakeLists.txt and Kconfig exist.
#   2. module.yml parses as YAML, names the module and points at existing files.
#   3. CMakeLists.txt parses (cmake -P reads the whole file before running it;
#      with no CONFIG_ set it does nothing) and its if()/endif() are balanced.
#   4. Every repository path the three files name exists.
#   5. The files name no showcase, yakogl or mcui file.
#
# Build (only when ZEPHYR_WORKSPACE and ZEPHYR_SDK_INSTALL_DIR are set, a west
# is found, and --no-build is not given): a minimal sample written under
# $TMPDIR is built with west for qemu_cortex_r5 with this module as an extra
# module. The result is printed as "zephyr build: ran, ok|failed" or
# "zephyr build: not run (reason)". A failed build is reported and does not
# change the exit status; a build that did not run proves nothing about the link.
#
# Exit: 0 all static checks pass, 1 a check failed, 2 usage or missing tool.
set -u
here=$(cd "$(dirname "$0")" && pwd)
build=1
root=
for a in "$@"; do
    case $a in
    --no-build) build=0 ;;
    -*) echo "usage: $0 [--no-build] [module-root]" >&2; exit 2 ;;
    *) root=$a ;;
    esac
done
[ -n "$root" ] || root=$(cd "$here/.." && pwd)
z=$root/zephyr
rc=0
bad() { echo "FAIL: $*" >&2; rc=1; }

for f in module.yml CMakeLists.txt Kconfig; do
    [ -f "$z/$f" ] || bad "zephyr/$f is missing"
done
[ "$rc" -eq 0 ] || exit 1

# 2. module.yml
if ! command -v python3 >/dev/null 2>&1; then
    echo "check-zephyr-module: python3 is needed" >&2
    exit 2
fi
paths=$(python3 -I - "$z/module.yml" <<'EOF'
import sys
text = open(sys.argv[1]).read()
try:
    import yaml
    d = yaml.safe_load(text)
except ImportError:
    # Fallback: the file is a two-level mapping of "key: value" lines.
    d, cur = {}, None
    for ln in text.splitlines():
        if not ln.strip() or ln.lstrip().startswith("#"):
            continue
        k, _, v = ln.strip().partition(":")
        v = v.strip()
        if ln[0] != " ":
            if v:
                d[k] = v
            else:
                cur = d.setdefault(k, {})
        else:
            cur[k] = v
except Exception as e:
    print("ERR yaml: %s" % e)
    sys.exit(0)
if not isinstance(d, dict) or not d.get("name"):
    print("ERR module.yml has no name")
    sys.exit(0)
b = d.get("build") or {}
for k in ("cmake", "kconfig"):
    if k in b:
        print("PATH", b[k])
print("NAME", d["name"])
EOF
)
case $paths in
*ERR*) bad "module.yml: $(printf '%s\n' "$paths" | sed -n 's/^ERR //p')" ;;
esac
for p in $(printf '%s\n' "$paths" | sed -n 's/^PATH //p'); do
    [ -e "$root/$p" ] || bad "module.yml names $p, which does not exist"
done
name=$(printf '%s\n' "$paths" | sed -n 's/^NAME //p')
[ "$name" = hwlayer-manager ] || bad "module name is '$name', CMakeLists.txt expects ZEPHYR_HWLAYER_MANAGER_MODULE_DIR"

# 3. CMake syntax and balance
if command -v cmake >/dev/null 2>&1; then
    cmake -P "$z/CMakeLists.txt" >/dev/null 2>&1 || bad "cmake -P cannot parse zephyr/CMakeLists.txt"
else
    echo "note: cmake not found, syntax parse skipped"
fi
ifs=$(grep -Ec '^[[:space:]]*if[[:space:]]*\(' "$z/CMakeLists.txt")
ends=$(grep -Ec '^[[:space:]]*endif[[:space:]]*\(' "$z/CMakeLists.txt")
[ "$ifs" -eq "$ends" ] || bad "CMakeLists.txt: $ifs if() against $ends endif()"
kifs=$(grep -Ec '^if ' "$z/Kconfig")
kends=$(grep -Ec '^endif' "$z/Kconfig")
[ "$kifs" -eq "$kends" ] || bad "Kconfig: $kifs if against $kends endif"

# 4. repository paths named in the files
for p in $(cat "$z/CMakeLists.txt" "$z/Kconfig" "$z/module.yml" |
    grep -Eo '(crates|backends|scripts|docs|include)/[A-Za-z0-9_./-]*[A-Za-z0-9_]' | sort -u); do
    [ -e "$root/$p" ] || bad "names $p, which does not exist"
done
case $(cat "$z/CMakeLists.txt") in
*'ZEPHYR_HWLAYER_MANAGER_MODULE_DIR'*) ;;
*) bad "CMakeLists.txt does not use ZEPHYR_HWLAYER_MANAGER_MODULE_DIR" ;;
esac

# 5. no showcase files
if grep -Eiq 'showcase|yakogl|mcui' "$z/CMakeLists.txt" "$z/Kconfig" "$z/module.yml"; then
    bad "a module file names a showcase, yakogl or mcui file"
fi
[ -z "$(find "$z" -type f ! -name module.yml ! -name CMakeLists.txt ! -name Kconfig)" ] ||
    bad "zephyr/ holds files other than module.yml, CMakeLists.txt and Kconfig"

[ "$rc" -eq 0 ] && echo "static checks: ok"

# Build
reason=
west=
if [ "$build" -eq 0 ]; then
    reason="--no-build"
elif [ -z "${ZEPHYR_WORKSPACE:-}" ] || [ -z "${ZEPHYR_SDK_INSTALL_DIR:-}" ]; then
    reason="ZEPHYR_WORKSPACE or ZEPHYR_SDK_INSTALL_DIR not set"
else
    west=$(command -v west 2>/dev/null || true)
    if [ -z "$west" ]; then
        for c in "${WEST:-}" "$ZEPHYR_WORKSPACE/../zephyr-venv/bin/west" "$ZEPHYR_WORKSPACE/.venv/bin/west"; do
            [ -n "$c" ] && [ -x "$c" ] && { west=$c; break; }
        done
    fi
    [ -n "$west" ] || reason="no west found"
    command -v cargo >/dev/null 2>&1 || reason="no cargo"
fi
if [ -n "$reason" ]; then
    echo "zephyr build: not run ($reason)"
else
    tmp=$(mktemp -d "${TMPDIR:-.}/zmod.XXXXXX") || exit 2
    trap 'rm -rf "$tmp"' EXIT HUP INT TERM
    mkdir -p "$tmp/sample"
    cat >"$tmp/sample/CMakeLists.txt" <<'EOF'
cmake_minimum_required(VERSION 3.20.0)
find_package(Zephyr REQUIRED HINTS $ENV{ZEPHYR_BASE})
project(module_sample C)
target_sources(app PRIVATE main.c)
EOF
    cat >"$tmp/sample/prj.conf" <<'EOF'
CONFIG_COMPOSITION_ENGINE=y
CONFIG_FPU=y
CONFIG_FP_HARDABI=y
EOF
    cat >"$tmp/sample/main.c" <<'EOF'
#include <composition_engine.h>
int main(void)
{
	return CE_ABI_CHECK() ? 0 : 1;
}
EOF
    ZEPHYR_BASE=$ZEPHYR_WORKSPACE/zephyr
    export ZEPHYR_BASE
    export ZEPHYR_TOOLCHAIN_VARIANT=zephyr
    if "$west" build -p always -b qemu_cortex_r5 -d "$tmp/build" "$tmp/sample" -- \
        -DZEPHYR_EXTRA_MODULES="$root" >"$tmp/build.log" 2>&1; then
        echo "zephyr build: ran, ok (qemu_cortex_r5, sample in \$TMPDIR; linked an image)"
    else
        echo "zephyr build: ran, failed; last lines:"
        tail -n 15 "$tmp/build.log" | sed 's/^/    /'
    fi
fi
exit "$rc"
