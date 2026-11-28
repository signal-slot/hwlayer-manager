#!/bin/sh
# Tests for check-twoplane-sanitize.sh: the SKIP path with a PATH that has no
# C compiler, a compiler that rejects -fsanitize, and the /tmp refusal.
set -u
here=$(cd "$(dirname "$0")" && pwd)
base=${TMPDIR:-$here/../target}
mkdir -p "$base"
tmp=$(mktemp -d "$base/sanitize-test.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
fails=0
check() {
    if [ "$2" -eq 0 ]; then echo "pass $1"; else echo "FAIL $1"; fails=$((fails + 1)); fi
}
sh_bin=$(command -v sh)

# A PATH with only the tools the script needs before it looks for a compiler.
bin=$tmp/bin
mkdir -p "$bin"
for t in dirname mkdir printf cat; do
    p=$(command -v "$t") && ln -s "$p" "$bin/$t"
done

out=$(PATH=$bin SANITIZE_WORK=$tmp/w1 CC= "$sh_bin" "$here/check-twoplane-sanitize.sh" 2>&1)
rc=$?
check "skip exits 0" "$rc"
case $out in *"SANITIZE SKIP: "*) r=0 ;; *) r=1 ;; esac
check "skip message" "$r"
case $out in *"SANITIZE PASS"* | *"SANITIZE FAIL"*) r=1 ;; *) r=0 ;; esac
check "skip prints no verdict" "$r"

# A compiler that rejects -fsanitize is a SKIP too.
cat > "$bin/clang" << 'EOS'
#!/bin/sh
echo "error: unsupported option -fsanitize" >&2
exit 1
EOS
chmod +x "$bin/clang"
out=$(PATH=$bin SANITIZE_WORK=$tmp/w2 "$sh_bin" "$here/check-twoplane-sanitize.sh" 2>&1)
rc=$?
check "unsupported compiler exits 0" "$rc"
case $out in *"SANITIZE SKIP: "*) r=0 ;; *) r=1 ;; esac
check "unsupported compiler skips" "$r"

# Work under /tmp is refused.
SANITIZE_WORK=/tmp/x "$sh_bin" "$here/check-twoplane-sanitize.sh" > /dev/null 2>&1
rc=$?
[ "$rc" -ne 0 ]
check "work under /tmp refused" "$?"

[ "$fails" -eq 0 ]
