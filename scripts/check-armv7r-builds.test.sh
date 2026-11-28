#!/bin/sh
# Test of check-armv7r-builds.sh with a fake cargo and rustup on PATH.
# Cases: target not installed (SKIP), both builds pass, one build fails.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-armv7r-builds.sh
tmp=$(mktemp -d "${TMPDIR:-/tmp}/armv7r-builds.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
bin=$tmp/bin
mkdir "$bin"

cat >"$bin/rustup" <<'F'
#!/bin/sh
echo thumbv7em-none-eabihf
if [ "${FAKE_INSTALLED:-1}" = 1 ]; then
	echo armv7r-none-eabihf
fi
F
cat >"$bin/cargo" <<'F'
#!/bin/sh
# FAKE_FAIL names the package whose build fails.
case " $* " in
*" -p ${FAKE_FAIL:-none} "*) exit 1 ;;
esac
exit 0
F
chmod +x "$bin/rustup" "$bin/cargo"

fails=0
check() { # name want_rc pattern...
	name=$1 want=$2
	shift 2
	rc=0
	out=$(PATH=$bin:$PATH sh "$script" 2>&1) || rc=$?
	bad=0
	if [ "$rc" -ne "$want" ]; then
		echo "FAIL $name: exit $rc, want $want"
		bad=1
	fi
	for pat in "$@"; do
		if ! printf '%s\n' "$out" | grep -E -- "$pat" >/dev/null; then
			echo "FAIL $name: missing '$pat' in: $out"
			bad=1
		fi
	done
	if [ "$bad" -eq 0 ]; then
		echo "ok $name"
	else
		fails=1
	fi
}

FAKE_INSTALLED=0 check skip 0 '^SKIP: target not installed'
export FAKE_INSTALLED=1
check pass 0 '^PASS armv7r composition-core$' \
	'^PASS armv7r composition-ffi-staticlib$'
FAKE_FAIL=composition-ffi-staticlib check one-fails 1 \
	'^PASS armv7r composition-core$' '^FAIL armv7r composition-ffi-staticlib$'

exit "$fails"
