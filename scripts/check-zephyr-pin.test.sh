#!/bin/sh
# Self-test for check-zephyr-pin.sh.
# Run: sh scripts/check-zephyr-pin.test.sh
here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-zephyr-pin.sh
fx=$here/testdata/check-zephyr-pin
fail=0

check() { # NAME WANT_RC PATTERN [ARGS]
	name=$1 want=$2 pat=$3
	shift 3
	got=$(sh "$script" "$@" 2>&1)
	rc=$?
	if [ "$rc" != "$want" ]; then
		echo "FAIL $name: exit $rc, want $want"; printf '%s\n' "$got"; fail=1
	elif [ -n "$pat" ] && ! printf '%s\n' "$got" | grep -Fq -- "$pat"; then
		echo "FAIL $name: output lacks '$pat'"; printf '%s\n' "$got"; fail=1
	else
		echo "ok   $name"
	fi
}

check match 0 "ok (pin v4.5.0)" --prepare "$fx/match/prepare-zephyr.sh" "$fx/match/doc.md"
check drift-tag 1 "doc.md:2: names v4.4.0, prepare-zephyr.sh pins v4.5.0" --prepare "$fx/drift-tag/prepare-zephyr.sh" "$fx/drift-tag/doc.md"
check drift-sha 1 "doc.md:2: names fedcba9876543210fedc, prepare-zephyr.sh pins 0123" --prepare "$fx/drift-sha/prepare-zephyr.sh" "$fx/drift-sha/doc.md"
check sha-prefix-ok 1 "1 drift line(s)" --prepare "$fx/drift-sha/prepare-zephyr.sh" "$fx/drift-sha/doc.md"
check allowed 0 "ok (pin v4.5.0)" --prepare "$fx/allowed/prepare-zephyr.sh" "$fx/allowed/doc.md"
check nopin 2 "no Zephyr pin" --prepare "$fx/nopin/prepare-zephyr.sh" "$fx/match/doc.md"
check missing-prepare 2 "cannot read" --prepare "$fx/none.sh"
check bad-option 2 "unknown option" --bogus
check missing-md 2 "cannot read" --prepare "$fx/match/prepare-zephyr.sh" "$fx/none.md"
check default-root 0 "ok (pin v4.5.0)" --prepare "$fx/match/prepare-zephyr.sh" --root "$fx/nowhere"

exit $fail
