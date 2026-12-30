#!/bin/sh
# Host measurement: stack frames of the C API entry points for armv7r (M3-05 input).
#
# Usage: scripts/measure-ffi-stack-armv7r.sh
#        scripts/measure-ffi-stack-armv7r.sh --report SIZES CALLS   (parser only)
#
# Builds composition-ffi-staticlib for armv7r-none-eabihf, release,
# --no-default-features --features panic-handler, with rustc's
# `-Z emit-stack-sizes` (nightly), reads the per-function frame sizes with
# `llvm-readobj --stack-sizes` and the call edges from `llvm-objdump -dr`:
# the relocations, and the direct bl/blx that have none (the assembler has
# resolved them, as in a Thumb self-call). It prints one line per exported ce_* function:
#
#   STACK ce_present frame=<bytes> depth=<bytes>|not-bounded (<reason>)
#
# frame is the function's own stack frame. depth is the worst-case sum of
# frames along the call graph, printed only when every call below the
# function is a direct call to a function with a known frame and the graph
# has no cycle. Anything else (indirect call, callee without a frame figure
# such as compiler-builtins, recursion) prints "not bounded", never a guess.
# A function that reaches a cycle gives recursion as the reason, even if it
# has other unknowns below it.
# Frames are as the compiler reports them: a frame does not include the
# 4/8 bytes of pushed return state beyond what the prologue accounts for, and
# interrupt use is not counted. These are HOST BUILD figures, not a board
# measurement.
#
# Environment:
#   STACK_TOOLCHAIN  rustup toolchain name, default nightly. It must have the
#                    armv7r-none-eabihf target installed.
#   STACK_RUSTC_BOOTSTRAP=1  use a non-nightly toolchain (e.g. STACK_TOOLCHAIN=
#                    stable) with RUSTC_BOOTSTRAP=1 to accept -Z flags. Opt-in.
#   STACK_TARGET_DIR build directory, default $TMPDIR (or <workspace>/target)
#                    /measure-ffi-stack-armv7r
#
# If the toolchain, the target or llvm-readobj/llvm-objdump is missing it
# prints "STACK SKIP: <reason>" and exits 0. Nothing is installed.
# Exit: 0 measured or skipped, 1 build or parse failure, 2 bad usage.
set -eu

# --report: SIZES is `llvm-readobj --stack-sizes` text, CALLS is
# `llvm-objdump -dr` text. Prints the STACK lines (ce_* only).
report() {
	awk '
	function num(s,    i, v, h) {
		if (s !~ /^0x/) return s + 0
		v = 0; h = "0123456789abcdef"; s = tolower(substr(s, 3))
		for (i = 1; i <= length(s); i++) v = v * 16 + index(h, substr(s, i, 1)) - 1
		return v
	}
	function strip(s) { sub(/^\.text\./, "", s); sub(/^\.text\.unlikely\./, "", s); return s }
	# a bl/blx line is held until the next line shows whether it has a relocation
	function direct() { if (target != "") edge[caller] = edge[caller] " " target; target = "" }
	# a function on a cycle that f reaches, or ""
	function cycle(f,    k, m, e, r) {
		if (seen[f] == 2) return ""
		if (seen[f] == 1) return f
		seen[f] = 1
		m = split(edge[f], e, " ")
		for (k = 1; k <= m; k++) {
			r = cycle(e[k])
			if (r != "") return r
		}
		seen[f] = 2
		return ""
	}
	FNR == 1 { file++ }
	file == 1 {
		if ($1 == "Functions:") {
			# "Functions: [a, b]" ; take the bracket contents
			line = $0
			sub(/^[^[]*\[/, "", line); sub(/\].*$/, "", line)
			n = split(line, fn, /, */)
			have = 1
		} else if ($1 == "Size:" && have) {
			sz = num($2)
			for (i = 1; i <= n; i++) size[fn[i]] = sz
			have = 0
		}
		next
	}
	file == 2 {
		if ($0 ~ /R_ARM_/) target = ""
		else direct()
		if (match($0, /^[0-9a-f]+ <[^>]+>:/)) {
			cur = $2; gsub(/[<>:]/, "", cur)
			known[cur] = 1
			next
		}
		if (cur == "") next
		if ($0 ~ /R_ARM_(CALL|JUMP24|THM_CALL|THM_JUMP24|THM_JUMP19|THM_JUMP11|THM_JUMP8|JUMP19|PC24)[ \t]/) {
			t = strip($NF)
			edge[cur] = edge[cur] " " t
			next
		}
		# bl/blx to an address, "<name>" or "<name+0xoff>". The conditions are
		# spelled out so that the branches bls, blo, blt and ble do not match.
		if (match($0, /[ \t]blx?(eq|ne|cs|hs|cc|lo|mi|pl|vs|vc|hi|ls|ge|lt|gt|le|al)?(\.[nw])?[ \t]+0x[0-9a-f]+[ \t]+<[^>]+>/)) {
			target = substr($0, RSTART, RLENGTH)
			sub(/^[^<]*</, "", target); sub(/>$/, "", target); sub(/\+0x[0-9a-f]+$/, "", target)
			target = strip(target)
			caller = cur
			next
		}
		# indirect call or jump through a register
		if ($0 ~ /[ \t]blx?[a-z]*[ \t]+(r[0-9]+|ip|lr|sp)[ \t]*$/ ||
		    $0 ~ /[ \t]bx[a-z]*[ \t]+(r[0-9]+|ip)[ \t]*$/ ||
		    ($0 ~ /[ \t]mov[a-z]*[ \t]+pc,/ && $0 !~ /pc,[ \t]*lr/) ||
		    ($0 ~ /[ \t]ldr[a-z]*[ \t]+pc,/ && $0 !~ /\[sp\]/)) {
			indirect[cur] = 1
		}
		next
	}
	function depth(f,    k, m, e, d, best, r) {
		if (f in memo) return memo[f]
		if (!(f in size)) { why[root] = "no frame figure for " f; return -1 }
		if (indirect[f]) { why[root] = "indirect call in " f; return -1 }
		best = 0
		m = split(edge[f], e, " ")
		for (k = 1; k <= m; k++) {
			d = depth(e[k])
			if (d < 0) return -1
			if (d > best) best = d
		}
		memo[f] = size[f] + best
		return memo[f]
	}
	END {
		direct()
		nout = 0
		for (f in size) if (f ~ /^ce_/) names[++nout] = f
		# sort names
		for (i = 2; i <= nout; i++) {
			v = names[i]
			for (j = i - 1; j >= 1 && names[j] > v; j--) names[j + 1] = names[j]
			names[j + 1] = v
		}
		for (i = 1; i <= nout; i++) {
			f = names[i]; root = f
			delete seen; delete why
			c = cycle(f)
			if (c != "") {
				self = index(edge[c] " ", " " c " ") ? "in" : "through"
				why[f] = "recursion " self " " c
				d = -1
			} else d = depth(f)
			if (d >= 0) printf "STACK %s frame=%d depth=%d\n", f, size[f], d
			else {
				r = why[f]; if (r == "") r = "call graph not resolvable"
				printf "STACK %s frame=%d depth=not-bounded (%s)\n", f, size[f], r
			}
		}
		if (nout == 0) exit 3
	}' "$1" "$2"
}

if [ $# -ge 1 ]; then
	if [ "$1" = --report ] && [ $# -eq 3 ]; then
		report "$2" "$3"
		exit $?
	fi
	echo "usage: $0 | $0 --report SIZES CALLS" >&2
	exit 2
fi

target=armv7r-none-eabihf
tc=${STACK_TOOLCHAIN:-nightly}
root=$(cd "$(dirname "$0")/.." && pwd)

skip() {
	echo "STACK SKIP: $1"
	exit 0
}

command -v rustc >/dev/null 2>&1 || skip "rustc not found"
command -v cargo >/dev/null 2>&1 || skip "cargo not found"
rustc "+$tc" -V >/dev/null 2>&1 || skip "toolchain $tc not installed"
if [ "$tc" != nightly ] && [ "${STACK_RUSTC_BOOTSTRAP:-0}" != 1 ]; then
	case $(rustc "+$tc" -V) in
	*nightly*) ;;
	*) skip "toolchain $tc is not nightly (set STACK_RUSTC_BOOTSTRAP=1 to use it)" ;;
	esac
fi
libdir=$(rustc "+$tc" --print target-libdir --target "$target" 2>/dev/null) || skip "target $target not known to $tc"
[ -d "$libdir" ] || skip "target $target not installed for toolchain $tc"

rdobj=$(command -v llvm-readobj 2>/dev/null || true)
objd=$(command -v llvm-objdump 2>/dev/null || true)
[ -n "$rdobj" ] || skip "llvm-readobj not found"
[ -n "$objd" ] || skip "llvm-objdump not found"

tdir=${STACK_TARGET_DIR:-${TMPDIR:-$root/target}/measure-ffi-stack-armv7r}
case $tdir in /tmp | /tmp/* | /var/tmp | /var/tmp/*) echo "STACK FAIL: build directory $tdir is under /tmp" >&2; exit 1 ;; esac
mkdir -p "$tdir"

cd "$root"
if [ "${STACK_RUSTC_BOOTSTRAP:-0}" = 1 ]; then RUSTC_BOOTSTRAP=1; export RUSTC_BOOTSTRAP; fi
# Separate flags so the host-side build scripts are unaffected: --target makes
# RUSTFLAGS apply to the target crates only (no proc-macros or build scripts here).
RUSTFLAGS="-Z emit-stack-sizes -C codegen-units=1" CARGO_TARGET_DIR="$tdir" \
	cargo "+$tc" build -q -p composition-ffi-staticlib --target "$target" --release \
	--no-default-features --features panic-handler 2>"$tdir/build.log" || {
	cat "$tdir/build.log" >&2
	echo "STACK FAIL: build failed" >&2
	exit 1
}

lib="$tdir/$target/release/libcomposition_engine.a"
[ -f "$lib" ] || { echo "STACK FAIL: $lib not built" >&2; exit 1; }

"$rdobj" --stack-sizes "$lib" >"$tdir/sizes.txt" 2>"$tdir/readobj.err" || true
"$objd" -dr "$lib" >"$tdir/calls.txt" 2>"$tdir/objdump.err" || true

if ! grep -q 'Functions:' "$tdir/sizes.txt"; then
	echo "STACK FAIL: no .stack_sizes entries found in $lib" >&2
	exit 1
fi

echo "# rustc: $(rustc "+$tc" -V)"
echo "# commit: $(git -C "$root" rev-parse --short=12 HEAD 2>/dev/null || echo unknown)"
echo "# target: $target release, --no-default-features --features panic-handler"
echo "# host build figures from -Z emit-stack-sizes, not a board measurement"
report "$tdir/sizes.txt" "$tdir/calls.txt" || { echo "STACK FAIL: no ce_* functions with frame figures" >&2; exit 1; }
