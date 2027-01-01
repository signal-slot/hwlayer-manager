#!/bin/sh
# Self-test for rt1170-blend-loop-check.py.
# Run: sh scripts/rt1170-blend-loop-check.test.sh
#
# The comparison is tested on stored disassembly, through a stand-in objdump
# that prints a text file. The last part builds the staticlib for
# thumbv7em-none-eabihf and checks it; without cargo, that target and an
# arm-zephyr-eabi-objdump it prints a skip line instead.
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
work=$(mktemp -d "${TMPDIR:-/tmp}/rt1170-loop-test.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM

# The closure as "arm-zephyr-eabi-objdump -d -C --no-show-raw-insn" printed it
# from libcomposition_engine.a (commit 4ccdb97ffaa9, rustc 1.100.1).
cat >"$work/stored.dis" <<'LISTING'
00000000 <composition_blend::blend::{closure#0}>:
   0:	push	{r4, r5, r6, r7, lr}
   2:	add	r7, sp, #12
   4:	stmdb	sp!, {r8, r9, sl, fp}
   8:	sub	sp, #44	@ 0x2c
   a:	cmp	r3, r2
   c:	bls.w	186 <composition_blend::blend::{closure#0}+0x186>
  10:	ldr.w	fp, [r0]
  14:	movw	sl, #32769	@ 0x8001
  18:	ldrd	r5, ip, [r0, #4]
  1c:	movt	sl, #32768	@ 0x8000
  20:	ldrd	r8, r4, [r0, #12]
  24:	ldr.w	r6, [fp, #16]
  28:	ldr	r5, [r5, #0]
  2a:	ldr	r4, [r4, #0]
  2c:	mul.w	lr, r6, r1
  30:	ldr	r6, [r0, #20]
  32:	add	r1, r5
  34:	str.w	r8, [sp, #4]
  38:	movs	r5, #0
  3a:	ldr	r6, [r6, #0]
  3c:	add	r6, r2
  3e:	mla	r1, r1, r4, r6
  42:	subs	r6, r3, r2
  44:	subs.w	r4, r8, r1
  48:	it	cc
  4a:	movcc	r4, r5
  4c:	str	r1, [sp, #0]
  4e:	add.w	r9, ip, r1, lsl #2
  52:	add.w	r1, r2, lr
  56:	str	r1, [sp, #40]	@ 0x28
  58:	mov.w	r1, lr, lsl #2
  5c:	add.w	r1, r1, r2, lsl #2
  60:	str	r1, [sp, #32]
  62:	ldr	r1, [r0, #32]
  64:	movw	lr, #32767	@ 0x7fff
  68:	str	r1, [sp, #28]
  6a:	ldr	r1, [r0, #28]
  6c:	str	r0, [sp, #8]
  6e:	ldr	r0, [r0, #24]
  70:	str	r4, [sp, #36]	@ 0x24
  72:	str	r1, [sp, #24]
  74:	str	r0, [sp, #20]
  76:	strd	fp, r6, [sp, #12]
  7a:	b.n	be <composition_blend::blend::{closure#0}+0xbe>
  7c:	mov.w	r2, r8, lsr #15
  80:	lsrs	r3, r3, #24
  82:	rsb	r2, r2, r2, lsl #8
  86:	mla	r0, r0, r3, r2
  8a:	add	r0, lr
  8c:	movw	lr, #32767	@ 0x7fff
  90:	umull	r0, r2, r0, sl
  94:	lsrs	r0, r2, #15
  96:	cmp	r0, #255	@ 0xff
  98:	mov.w	r0, #255	@ 0xff
  9c:	it	cc
  9e:	lsrcc	r0, r2, #15
  a0:	lsls	r0, r0, #24
  a2:	orr.w	r1, r4, r1, lsl #8
  a6:	orr.w	r1, r1, r6, lsl #16
  aa:	ldrd	fp, r6, [sp, #12]
  ae:	orr.w	r3, r0, r1
  b2:	adds	r0, r5, #1
  b4:	str.w	r3, [r9, r5, lsl #2]
  b8:	cmp	r6, r0
  ba:	mov	r5, r0
  bc:	beq.n	18a <composition_blend::blend::{closure#0}+0x18a>
  be:	ldr	r0, [sp, #40]	@ 0x28
  c0:	ldr.w	ip, [fp, #4]
  c4:	adds	r3, r0, r5
  c6:	cmp	r3, ip
  c8:	bcs.n	1ae <composition_blend::blend::{closure#0}+0x1ae>
  ca:	ldr	r0, [sp, #36]	@ 0x24
  cc:	cmp	r0, r5
  ce:	beq.n	19c <composition_blend::blend::{closure#0}+0x19c>
  d0:	ldr	r0, [sp, #28]
  d2:	ldr.w	r2, [fp]
  d6:	ldr	r4, [sp, #32]
  d8:	ldrb.w	ip, [r0]
  dc:	ldr	r0, [sp, #24]
  de:	add	r2, r4
  e0:	ldr.w	r3, [r9, r5, lsl #2]
  e4:	ldr.w	r4, [r2, r5, lsl #2]
  e8:	ldr	r1, [r0, #0]
  ea:	ldr	r0, [sp, #20]
  ec:	ldrb	r0, [r0, #0]
  ee:	cmp	r0, #2
  f0:	bne.n	f6 <composition_blend::blend::{closure#0}+0xf6>
  f2:	movs	r2, #255	@ 0xff
  f4:	b.n	fa <composition_blend::blend::{closure#0}+0xfa>
  f6:	lsrs	r2, r4, #24
  f8:	beq.n	b2 <composition_blend::blend::{closure#0}+0xb2>
  fa:	muls	r2, r1
  fc:	cmp	r0, #1
  fe:	uxtb	r0, r4
 100:	uxtb.w	fp, r3
 104:	add.w	r2, r2, r2, lsl #8
 108:	add	r2, lr
 10a:	umull	r6, r8, r2, sl
 10e:	it	eq
 110:	moveq.w	r1, r8, lsr #15
 114:	ubfx	r2, r4, #8, #8
 118:	ubfx	r4, r4, #16, #8
 11c:	mul.w	r6, r1, r0
 120:	movw	r0, #65535	@ 0xffff
 124:	muls	r2, r1
 126:	sub.w	r0, r0, r8, lsr #15
 12a:	muls	r1, r4
 12c:	ubfx	r4, r3, #16, #8
 130:	mla	fp, r0, fp, r6
 134:	ubfx	r6, r3, #8, #8
 138:	mla	r2, r0, r6, r2
 13c:	mla	r1, r0, r4, r1
 140:	add	r2, lr
 142:	umull	r2, r4, r2, sl
 146:	add	r1, lr
 148:	add.w	r2, fp, lr
 14c:	umull	r2, r6, r2, sl
 150:	umull	r1, r2, r1, sl
 154:	lsrs	r1, r4, #15
 156:	cmp	r1, #255	@ 0xff
 158:	mov.w	r1, #255	@ 0xff
 15c:	it	cc
 15e:	lsrcc	r1, r4, #15
 160:	lsrs	r4, r6, #15
 162:	cmp	r4, #255	@ 0xff
 164:	mov.w	r4, #255	@ 0xff
 168:	it	cc
 16a:	lsrcc	r4, r6, #15
 16c:	lsrs	r6, r2, #15
 16e:	cmp	r6, #255	@ 0xff
 170:	mov.w	r6, #255	@ 0xff
 174:	it	cc
 176:	lsrcc	r6, r2, #15
 178:	cmp.w	ip, #0
 17c:	bne.w	7c <composition_blend::blend::{closure#0}+0x7c>
 180:	mov.w	r0, #4278190080	@ 0xff000000
 184:	b.n	a2 <composition_blend::blend::{closure#0}+0xa2>
 186:	subs	r6, r3, r2
 188:	b.n	18c <composition_blend::blend::{closure#0}+0x18c>
 18a:	ldr	r0, [sp, #8]
 18c:	ldr	r0, [r0, #36]	@ 0x24
 18e:	ldr	r1, [r0, #0]
 190:	add	r1, r6
 192:	str	r1, [r0, #0]
 194:	add	sp, #44	@ 0x2c
 196:	ldmia.w	sp!, {r8, r9, sl, fp}
 19a:	pop	{r4, r5, r6, r7, pc}
 19c:	ldr	r0, [sp, #0]
 19e:	movw	r2, #0
 1a2:	ldr	r1, [sp, #4]
 1a4:	movt	r2, #0
 1a8:	add	r0, r5
 1aa:	bl	0 <core::panicking::panic_bounds_check>
 1ae:	movw	r2, #0
 1b2:	mov	r0, r3
 1b4:	movt	r2, #0
 1b8:	mov	r1, ip
 1ba:	bl	0 <core::panicking::panic_bounds_check>
LISTING

python3 -I - "$here" "$work" <<'PY'
import os
import re
import subprocess
import sys

here, work = sys.argv[1:]
script = os.path.join(here, "rt1170-blend-loop-check.py")
reference = os.path.join(here, "rt1170-blend-loop-check.ref.txt")
page = os.path.join(here, os.pardir, "docs", "rt1170-blend-expectation.md")
failed = []


def expect(name, cond, detail=""):
    print("%s: %s" % ("ok" if cond else "FAIL", name))
    if not cond:
        failed.append(name)
        if detail:
            print(detail)


def write(name, text):
    path = os.path.join(work, name)
    with open(path, "w") as f:
        f.write(text)
    return path


# The stand-in "objdump" prints its last argument, which is the listing itself.
fake = write("objdump", '#!/bin/sh\nfor a; do f=$a; done\nexec cat -- "$f"\n')
os.chmod(fake, 0o755)


def run(*args, env=None):
    r = subprocess.run([sys.executable, "-I", script] + list(args), env=env,
                       stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    return r.returncode, r.stdout, r.stderr


def check(name, text, status, *wanted):
    got, out, err = run("--objdump", fake, write("case.dis", text))
    expect(name, got == status and all(w in out + err for w in wanted),
           "exit %d\n%s%s" % (got, out, err))


with open(os.path.join(work, "stored.dis")) as f:
    stored = f.read()
with open(reference) as f:
    ref = [x for x in f.read().split("\n") if x and not x.startswith("#")]


def changed(old, new):
    assert stored.count(old) == 1, old
    return stored.replace(old, new)


def moved(match):
    return "%x" % (int(match.group(0), 16) + 0x30008930)


check("the stored listing is the reference loop", stored, 0, "same loop")
relocated = re.sub(r"(?m)^ *[0-9a-f]+(?=:\t)|^[0-9a-f]{8}(?= <)|"
                   r"(?<![\w#\[])[0-9a-f]+(?= <_?[<a-z])", moved, stored)
assert relocated != stored
check("the same loop at other addresses", relocated, 0, "same loop")
check("a change before the loop is not compared",
      changed("\tsub\tsp, #44", "\tsub\tsp, #52"), 0, "same loop")

check("a changed instruction",
      changed("\tumull\tr2, r4, r2, sl", "\tudiv\tr4, r2, sl"),
      1, "DIFFERENT loop", "no longer apply", "\n+udiv r4, r2, sl",
      "\n-umull r2, r4, r2, sl")
check("a changed constant",
      changed("movw\tr0, #65535", "movw\tr0, #65534"), 1, "+movw r0, #65534")


def lines_with(what):
    return [x for x in stored.split("\n") if what in x]


line = lines_with("\tsub.w\tr0, r0, r8, lsr #15")[0]
check("a removed instruction", stored.replace(line + "\n", ""), 1,
      "92 instructions, reference 93")
check("an added instruction",
      stored.replace(line + "\n", line + "\n" + line + "\n"), 1,
      "94 instructions, reference 93")
line = lines_with("\tbeq.n\t")[-1]
assert "+0xb2>" in line
check("a branch to another place",
      stored.replace(line, re.sub(r"beq\.n\t[0-9a-f]+", "beq.n\t%x" % int(
          lines_with("\tcmp\tr6, r0")[0].split(":")[0], 16), line)),
      1, "DIFFERENT loop")
check("a function without a loop",
      stored.split("\n")[0] + "\n   0:\tbx\tlr\n", 1, "No backward branch")
check("a second, different copy",
      stored + "\n" + changed("movw\tr0, #65535", "movw\tr0, #1"), 1,
      "+movw r0, #1")
check("another symbol only", stored.replace("{closure#0}", "{closure#1}"), 2,
      "not found")

got, out, err = run("--objdump", fake, "--print", write("case.dis", stored))
expect("--print gives the reference", got == 0 and out.split("\n")[:-1] == ref,
       "exit %d\n%s%s" % (got, out, err))

listing = write("case.dis", stored)
no_sdk = {k: v for k, v in os.environ.items() if k != "ZEPHYR_SDK_INSTALL_DIR"}
for name, args, env in (
        ("no file argument", [], None),
        ("an unknown option", ["--frobnicate", listing], None),
        ("a missing file", ["--objdump", fake, listing + ".none"], None),
        ("a missing objdump", ["--objdump", fake + ".none", listing], None),
        ("no SDK and no --objdump", [listing], no_sdk),
        ("an SDK without objdump", [listing],
         dict(no_sdk, ZEPHYR_SDK_INSTALL_DIR=work)),
        ("an objdump that fails", ["--objdump", "false", listing], None)):
    got, out, err = run(*args, env=env)
    expect("exit 2: " + name, got == 2 and "Traceback" not in err,
           "exit %d\n%s%s" % (got, out, err))


# The expectation page lists the XRGB8888 path in execution order, with the
# addresses of an image. In address order it must be the reference without the
# ARGB8888 block, which is the first 13 instructions of the loop.
def instructions(lines):
    return [re.sub(r"(?<= )(?:L|exit)\d+$", "*", x)
            for x in lines if not x.endswith(":")]


with open(page) as f:
    text = f.read()
section = text.split("\n## 2. Instructions per pixel")[1]
block = section.split("```asm\n")[1].split("```")[0]
listed = sorted((int(m.group(1), 16), m.group(2).split("@")[0])
                for m in re.finditer(r"(?m)^([0-9a-f]{8}): (.*)$", block))


def operands(text):
    text = " ".join(text.split())
    return re.sub(r"[0-9a-f]{8} <[^>]*>$", "*", text)


listed = [operands(t) for _, t in listed]
ours = instructions(ref)
expect("the page lists 80 instructions", len(listed) == 80, str(len(listed)))
expect("the page's listing is the reference without the ARGB8888 block",
       ours[13:] == listed,
       "\n".join("%s | %s" % p for p in zip(ours[13:], listed) if p[0] != p[1]))

sys.exit(1 if failed else 0)
PY
status=$?

# The real build.
objdump=
for f in "${ZEPHYR_SDK_INSTALL_DIR:-/nonexistent}"/gnu/arm-zephyr-eabi/bin/arm-zephyr-eabi-objdump \
    "${ZEPHYR_SDK_INSTALL_DIR:-/nonexistent}"/arm-zephyr-eabi/bin/arm-zephyr-eabi-objdump; do
    [ -x "$f" ] && objdump=$f && break
done
target=thumbv7em-none-eabihf
libdir=$(cd "$root" && rustc --print target-libdir --target $target 2>/dev/null)
if [ -z "$objdump" ]; then
    echo "skip: staticlib check (no arm-zephyr-eabi-objdump under ZEPHYR_SDK_INSTALL_DIR)"
elif ! command -v cargo >/dev/null 2>&1; then
    echo "skip: staticlib check (no cargo)"
elif [ -z "$libdir" ] || [ ! -d "$libdir" ]; then
    echo "skip: staticlib check (no Rust target $target)"
else
    out=${CARGO_TARGET_DIR:-target}
    case $out in /*) ;; *) out=$root/$out ;; esac
    if (cd "$root" && CARGO_TARGET_DIR=$out cargo build --locked -q \
        -p composition-ffi-staticlib --no-default-features \
        --features panic-handler --target $target --release) &&
        python3 -I "$here/rt1170-blend-loop-check.py" \
            "$out/$target/release/libcomposition_engine.a"; then
        echo "ok: the staticlib of this tree has the reference loop"
    else
        echo "FAIL: the staticlib of this tree"
        status=1
    fi
fi

[ "$status" -eq 0 ] && echo "rt1170-blend-loop-check: all tests passed"
exit "$status"
