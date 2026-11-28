#!/bin/sh
# Build the host static library of composition-ffi-staticlib, compile
# examples/c/advise_min.c against it, run it, and compare what it prints
# with examples/c/advise_min.expected.
#
# Usage: sh examples/c/build-and-run.sh
#
# Host-only: everything is built and run on this machine; nothing here says
# anything about a board or a display. Needs cargo and a C compiler ($CC,
# default cc). Scratch is under ${TMPDIR:-.} and removed on exit.
#
# Exit status: 0 when the output matches the expected file, 1 otherwise
# (also 1 when the build or the run fails).
set -eu

cd "$(dirname "$0")/../.."

tmp=$(mktemp -d "${TMPDIR:-.}/c-advise-min.XXXXXX")
trap 'rm -rf "$tmp"' EXIT HUP INT TERM

echo "==> cargo build -p composition-ffi-staticlib --lib --release"
# The path of the static library comes from Cargo's JSON messages; the layout
# of the target directory is not a stable interface (Cargo 1.100 changed it).
cargo build --locked -p composition-ffi-staticlib --lib --release \
	--message-format=json-render-diagnostics >"$tmp/cargo.json"
lib=$(grep -o '"[^"]*libcomposition_engine\.a"' "$tmp/cargo.json" | head -n 1 | tr -d '"')
if [ -z "$lib" ] || [ ! -f "$lib" ]; then
	echo "error: cargo reported no libcomposition_engine.a (see cargo output above)" >&2
	exit 1
fi

cc=${CC:-cc}
echo "==> $cc -std=c99 -Wall -Wextra -Werror -pedantic"
# -lpthread -ldl -lm: what the Rust standard library needs on a Linux host.
"$cc" -std=c99 -Wall -Wextra -Werror -pedantic \
	-I crates/composition-ffi/include \
	examples/c/advise_min.c \
	"$lib" -lpthread -ldl -lm \
	-o "$tmp/advise_min"

echo "==> run"
"$tmp/advise_min" >"$tmp/out.txt"

echo "==> compare with examples/c/advise_min.expected"
if cmp -s "$tmp/out.txt" examples/c/advise_min.expected; then
	cat "$tmp/out.txt"
	echo "PASS  output matches examples/c/advise_min.expected"
else
	echo "FAIL  output differs from examples/c/advise_min.expected:" >&2
	diff -u examples/c/advise_min.expected "$tmp/out.txt" >&2 || true
	exit 1
fi
