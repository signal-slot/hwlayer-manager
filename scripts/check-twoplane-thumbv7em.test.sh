#!/bin/sh
# Tests for check-twoplane-thumbv7em.sh with stub cargo and rustup on PATH:
# skip, pass, build fail, outside dependency, usage. Nothing is built.
set -u
here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-twoplane-thumbv7em.sh
tmp=$(mktemp -d "${TMPDIR:-/tmp}/thumbv7em.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
fails=0
ok() { echo "pass $1"; }
bad() { echo "FAIL $1"; fails=$((fails + 1)); }
has() { case $1 in *"$2"*) return 0 ;; *) return 1 ;; esac; }

root=$(cd "$here/.." && pwd)
sys=$tmp/sys
mkdir -p "$sys"
for t in sh dirname grep cat rm python3 mktemp; do
	p=$(command -v "$t") && ln -s "$p" "$sys/$t"
done
stubs=$tmp/stubs
mkdir -p "$stubs"
cat >"$stubs/rustup" <<'EOS'
#!/bin/sh
printf '%s\n' $STUB_TARGETS
EOS
cat >"$stubs/cargo" <<'EOS'
#!/bin/sh
echo "cargo $*" >>"$STUB_LOG"
case $1 in
metadata) cat "$STUB_META"; exit 0 ;;
build)
	if [ "$STUB_BUILD_FAIL" = 1 ]; then
		echo "error: stub build error" >&2
		exit 101
	fi
	exit 0 ;;
esac
exit 9
EOS
chmod +x "$stubs/rustup" "$stubs/cargo"
sh_bin=$(command -v sh)

mkmeta() { # dependency json list
	cat >"$tmp/meta.json" <<EOS
{"workspace_root":"$root","workspace_members":["tp 0.1.0"],
 "packages":[{"name":"composition-twoplane","id":"tp 0.1.0","dependencies":[$1]}]}
EOS
}
run() {
	: >"$tmp/log"
	out=$(STUB_LOG=$tmp/log STUB_META=$tmp/meta.json PATH=$stubs:$sys "$sh_bin" "$script" "$@" 2>&1)
	rc=$?
	log=$(cat "$tmp/log")
}
STUB_BUILD_FAIL=0
export STUB_BUILD_FAIL
inner="{\"name\":\"composition-core\",\"source\":null,\"kind\":null,\"path\":\"$root/crates/composition-core\"}"
mkmeta "$inner"

STUB_TARGETS="armv7r-none-eabihf"
export STUB_TARGETS
run
if [ $rc -eq 2 ] && [ "$out" = "THUMBV7EM SKIP: target not installed" ]; then ok skip; else bad "skip ($rc: $out)"; fi
if has "$log" cargo; then bad skip-ran-cargo; else ok skip-no-cargo; fi

STUB_TARGETS="thumbv7em-none-eabihf"
export STUB_TARGETS
run
if [ $rc -eq 0 ] && has "$out" "THUMBV7EM PASS"; then ok pass; else bad "pass ($rc: $out)"; fi
if has "$log" "cargo build -p composition-twoplane --target thumbv7em-none-eabihf"; then ok pass-build; else bad pass-build; fi

STUB_BUILD_FAIL=1
export STUB_BUILD_FAIL
run
if [ $rc -eq 1 ] && has "$out" "THUMBV7EM FAIL: composition-twoplane does not build"; then ok fail-build; else bad "fail-build ($rc: $out)"; fi
STUB_BUILD_FAIL=0
export STUB_BUILD_FAIL

mkmeta "$inner,{\"name\":\"libc\",\"source\":\"registry+https://x\",\"kind\":null,\"path\":null}"
run
if [ $rc -eq 1 ] && has "$out" "THUMBV7EM FAIL" && has "$out" libc; then ok fail-registry-dep; else bad "fail-registry-dep ($rc: $out)"; fi
if has "$log" "cargo build"; then bad dep-fail-built; else ok dep-fail-no-build; fi

mkmeta "{\"name\":\"elsewhere\",\"source\":null,\"kind\":null,\"path\":\"/opt/elsewhere\"}"
run
if [ $rc -eq 1 ] && has "$out" elsewhere; then ok fail-outside-path; else bad "fail-outside-path ($rc: $out)"; fi

mkmeta "$inner,{\"name\":\"tempfile\",\"source\":\"registry+https://x\",\"kind\":\"dev\",\"path\":null}"
run
if [ $rc -eq 0 ]; then ok dev-dep-ignored; else bad "dev-dep-ignored ($rc: $out)"; fi

run extra
if [ $rc -eq 2 ]; then ok usage; else bad "usage ($rc)"; fi

if [ $fails -ne 0 ]; then echo "$fails failed"; exit 1; fi
echo "all passed"
