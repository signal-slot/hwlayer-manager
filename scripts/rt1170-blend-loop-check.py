#!/usr/bin/env python3
"""Check that an RT1170 build links the pixel loop the blend bounds describe.

Usage: rt1170-blend-loop-check.py [--objdump PATH] [--print] FILE

FILE is an ELF image or libcomposition_engine.a for thumbv7em. The pixel loop
of composition_blend::blend::{closure#0} is taken from objdump's disassembly,
its addresses are replaced by labels, and the result is compared with
rt1170-blend-loop-check.ref.txt beside this file. See
rt1170-blend-loop-check-README.md. Exit 0: same loop; 1: different loop;
2: usage, missing tool, unreadable file or symbol not found.
"""
import argparse
import difflib
import os
import re
import shutil
import subprocess
import sys

PROG = "rt1170-blend-loop-check"
REFERENCE = os.path.join(os.path.dirname(os.path.abspath(__file__)),
                         PROG + ".ref.txt")
# The per-span pixel loop, as docs/composition-blend-thumbv7em-codegen.md
# names it. The demangled name has no crate hash, unlike the mangled one.
SYMBOL = "composition_blend::blend::{closure#0}"
# The longest diff that is printed.
DIFF_LINES = 60

FUNCTION = re.compile(r"^[0-9a-f]+ <(?P<name>.*)>:$")
INSTRUCTION = re.compile(r"^\s*(?P<addr>[0-9a-f]+):\t(?P<text>.*)$")
CONDITION = "(?:eq|ne|cs|hs|cc|lo|mi|pl|vs|vc|hi|ls|ge|lt|gt|le|al)"
# b, b<cond>, cbz and cbnz; not bl, blx, bx, bic or bfi.
BRANCH = re.compile(r"^(?:b%s?(?:\.[nw])?|cbn?z)$" % CONDITION)
TARGET = re.compile(r"(?P<addr>[0-9a-f]+) <[^\t]*>$")


class Error(Exception):
    pass


def find_objdump(option):
    if option:
        found = shutil.which(option)
        if not found:
            raise Error("objdump not found or not executable: %s" % option)
        return found
    sdk = os.environ.get("ZEPHYR_SDK_INSTALL_DIR")
    if not sdk:
        raise Error("ZEPHYR_SDK_INSTALL_DIR is not set; give --objdump")
    name = os.path.join("arm-zephyr-eabi", "bin", "arm-zephyr-eabi-objdump")
    # Zephyr SDK 1.x keeps the GNU toolchains under gnu/; 0.x did not.
    for prefix in ("gnu", ""):
        found = shutil.which(os.path.join(sdk, prefix, name))
        if found:
            return found
    raise Error("no arm-zephyr-eabi-objdump under %s; give --objdump" % sdk)


def disassemble(objdump, path):
    if not os.path.isfile(path):
        raise Error("not a file: %s" % path)
    command = [objdump, "-d", "-C", "--no-show-raw-insn",
               os.path.abspath(path)]
    try:
        run = subprocess.run(command, stdout=subprocess.PIPE,
                             stderr=subprocess.PIPE, errors="replace",
                             env=dict(os.environ, LC_ALL="C"))
    except OSError as e:
        raise Error("cannot run %s: %s" % (objdump, e.strerror))
    if run.returncode != 0:
        raise Error("objdump failed on %s: %s" % (path, run.stderr.strip()))
    return run.stdout


def functions(listing):
    """Every copy of SYMBOL, each as a list of (address, instruction text)."""
    found = []
    current = None
    for line in listing.split("\n"):
        start = FUNCTION.match(line)
        if start:
            current = None
            if start.group("name") == SYMBOL:
                current = []
                found.append(current)
            continue
        if not line.strip():
            current = None
            continue
        if current is None:
            continue
        instruction = INSTRUCTION.match(line)
        if instruction:
            text = instruction.group("text").split("@")[0].strip()
            current.append((int(instruction.group("addr"), 16), text))
    return found


def branch_target(text):
    parts = text.split(None, 1)
    if len(parts) != 2 or not BRANCH.match(parts[0]):
        return None
    target = TARGET.search(parts[1])
    return int(target.group("addr"), 16) if target else None


def pixel_loop(code):
    """The instructions from the first target of a backward branch to the last
    backward branch. Empty when the function has no backward branch."""
    if not code:
        return []
    first = code[0][0]
    back = []
    for addr, text in code:
        target = branch_target(text)
        if target is not None and first <= target <= addr:
            back.append((target, addr))
    if not back:
        return []
    low = min(t for t, _ in back)
    high = max(a for _, a in back)
    return [(a, t) for a, t in code if low <= a <= high]


def normalise(loop):
    """Lines without addresses: "L<n>:" marks a target inside the loop, and
    "exit<n>" stands for a target outside it."""
    inside = {a for a, _ in loop}
    targets = {branch_target(t) for _, t in loop} & inside
    labels = {a: "L%d" % n for n, a in enumerate(sorted(targets), 1)}
    exits = {}
    lines = []
    for addr, text in loop:
        if addr in labels:
            lines.append(labels[addr] + ":")
        target = branch_target(text)
        if target is not None:
            if target in labels:
                name = labels[target]
            else:
                name = exits.setdefault(target, "exit%d" % (len(exits) + 1))
            text = TARGET.sub(name, text)
        lines.append(" ".join(text.split()))
    return lines


def read_reference():
    try:
        with open(REFERENCE, encoding="utf-8") as f:
            text = f.read()
    except (OSError, UnicodeError) as e:
        raise Error("cannot read the reference: %s" % e)
    lines = [x.strip() for x in text.split("\n")]
    lines = [x for x in lines if x and not x.startswith("#")]
    if not lines:
        raise Error("the reference is empty: %s" % REFERENCE)
    return lines


def count(lines):
    return sum(1 for x in lines if not x.endswith(":"))


def main():
    parser = argparse.ArgumentParser(
        prog=PROG, description="Compare the linked blend pixel loop with the "
        "one the RT1170 bounds describe.")
    parser.add_argument("file", metavar="FILE",
                        help="an ELF image or libcomposition_engine.a")
    parser.add_argument("--objdump", metavar="PATH",
                        help="default: the one under ZEPHYR_SDK_INSTALL_DIR")
    parser.add_argument("--print", action="store_true", dest="show",
                        help="write the normalised loop and compare nothing")
    args = parser.parse_args()
    try:
        objdump = find_objdump(args.objdump)
        copies = functions(disassemble(objdump, args.file))
        if not copies:
            raise Error("symbol %s not found in %s" % (SYMBOL, args.file))
        loops = [normalise(pixel_loop(c)) for c in copies]
        if args.show:
            if any(x != loops[0] for x in loops):
                raise Error("%d copies of the symbol with different loops"
                            % len(loops))
            if not loops[0]:
                raise Error("%s has no loop" % SYMBOL)
            print("\n".join(loops[0]))
            return 0
        reference = read_reference()
    except Error as e:
        print("%s: %s" % (PROG, e), file=sys.stderr)
        return 2

    different = [x for x in loops if x != reference]
    if not different:
        print("%s: same loop as the reference (%d instructions): %s"
              % (PROG, count(reference), args.file))
        return 0
    loop = different[0]
    print("%s: DIFFERENT loop in %s (%d instructions, reference %d)"
          % (PROG, args.file, count(loop), count(reference)))
    print("The bounds in docs/rt1170-blend-expectation.md, and "
          "scripts/rt1170-blend-bounds.py which reads them, no longer apply "
          "to this build.")
    if not loop:
        print("No backward branch was found in %s." % SYMBOL)
    diff = list(difflib.unified_diff(reference, loop, "reference", "this build",
                                     n=2, lineterm=""))
    print("\n".join(diff[:DIFF_LINES]))
    if len(diff) > DIFF_LINES:
        print("... %d more diff lines; see --print" % (len(diff) - DIFF_LINES))
    return 1


if __name__ == "__main__":
    sys.exit(main())
