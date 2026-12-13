#!/bin/sh
# Host test for am62p-aarch64-cc.sh: fake compilers, no download.
set -u
here=$(cd "$(dirname "$0")" && pwd)
script=$here/am62p-aarch64-cc.sh
base=${TMPDIR:-$HOME/.cache}
case $base in /tmp|/tmp/*|/var/tmp|/var/tmp/*) base=$HOME/.cache ;; esac
mkdir -p "$base" || exit 1
tmp=$(mktemp -d "$base/aarch64cctest.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
fails=0
ok() { echo "pass $1"; }
bad() { echo "FAIL $1"; fails=$((fails + 1)); }
eq() { if [ "$2" = "$3" ]; then ok "$1"; else bad "$1 (got '$2', want '$3')"; fi; }
has() { case $2 in *"$3"*) ok "$1" ;; *) bad "$1 (missing '$3' in '$2')" ;; esac; }

# fake compiler: records its arguments, creates the -o file
mkfake() { # dir name
    mkdir -p "$1"
    cat > "$1/$2" <<'F'
#!/bin/sh
echo "$@" > "${FAKE_LOG:?}"
while [ $# -gt 0 ]; do [ "$1" = -o ] && : > "$2"; shift; done
F
    chmod +x "$1/$2"
}
bin=$tmp/bin
mkfake "$bin" aarch64-linux-gnu-gcc
export FAKE_LOG=$tmp/log
export CONNECTED_DEPS_DIR=$tmp/deps
PATH=$bin:$PATH

# PATH compiler is used, no cache created
eq print-cc-path "$(bash "$script" --print-cc)" "$bin/aarch64-linux-gnu-gcc"
[ ! -e "$tmp/deps" ] && ok no-cache-for-path-cc || bad no-cache-for-path-cc

# argument handling
echo 'int main(void){return 0;}' > "$tmp/a.c"
bash "$script" -o "$tmp/out" "$tmp/a.c" "$tmp/b.c" -DX=1 -I"$tmp" >/dev/null 2>&1
eq rc-build "$?" 0
line=$(cat "$FAKE_LOG")
has flags "$line" "-static -O2 -Wall -Wextra -Werror"
has srcs "$line" "$tmp/a.c $tmp/b.c"
has cflags "$line" "-DX=1 -I$tmp"
has out "$line" "-o $tmp/out"
[ -f "$tmp/out" ] && ok out-created || bad out-created
bash "$script" "$tmp/a.c" >/dev/null 2>&1; eq rc-no-o "$?" 1
bash "$script" -o "$tmp/out" >/dev/null 2>&1; eq rc-no-src "$?" 1

# cache path: pre-populated Arm toolchain, PATH compiler skipped
ver=$(sed -n 's/^ver=//p' "$script")
name=arm-gnu-toolchain-$ver-x86_64-aarch64-none-linux-gnu
mkfake "$tmp/deps/arm-gnu-aarch64/$ver/$name/bin" aarch64-none-linux-gnu-gcc
want=$tmp/deps/arm-gnu-aarch64/$ver/$name/bin/aarch64-none-linux-gnu-gcc
eq cache-path "$(HWL_AARCH64_CC_FORCE_ARM=1 bash "$script" --print-cc)" "$want"
rm "$bin/aarch64-linux-gnu-gcc"
eq cache-path-no-gcc "$(bash "$script" --print-cc)" "$want"
bash "$script" -o "$tmp/out2" "$tmp/a.c" >/dev/null 2>&1; eq rc-cache-build "$?" 0
has cache-cc-used "$(cat "$FAKE_LOG")" "-o $tmp/out2"

# refusals, before any download
for d in /tmp/x /var/tmp/x "$(cd "$here/.." && pwd)/c"; do
    msg=$(CONNECTED_DEPS_DIR=$d bash "$script" --print-cc 2>&1); rc=$?
    eq "refuse-rc $d" "$rc" 1
    has "refuse-msg $d" "$msg" "set CONNECTED_DEPS_DIR elsewhere"
done

[ "$fails" -eq 0 ] && { echo "all passed"; exit 0; }
echo "$fails failed"; exit 1
