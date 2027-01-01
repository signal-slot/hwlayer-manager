#!/bin/sh
# Self-test of rt1170-blend-check-report.py with SYNTHETIC logs, generated from
# the app's src/vectors.h and src/main.c. No board log and no board result here.
set -u

here=$(cd "$(dirname "$0")" && pwd)
report=$here/rt1170-blend-check-report.py
app=$here/../tests/board/rt1170_blend_check/src
dir=$(mktemp -d) || exit 1
trap 'rm -rf "$dir"' EXIT

fails=0
fail() {
    echo "FAIL: $*" >&2
    fails=$((fails + 1))
}

# The generator reads the table and the placements, checks that the printk
# formats are those the report was written for, and writes the logs through
# them.
cat >"$dir/gen.py" <<'EOF'
import re
import sys

d, app = sys.argv[1], sys.argv[2]


def source(name):
    with open(app + "/" + name, encoding="utf-8") as f:
        return re.sub(r"/\*.*?\*/", "", f.read(), flags=re.S)


main_c, vectors = source("main.c"), source("vectors.h")
found = []
for m in re.finditer(r'\bprintk\(\s*((?:(?:"(?:\\.|[^"\\])*"|PRId64)\s*)+)', main_c):
    parts = re.findall(r'"((?:\\.|[^"\\])*)"|PRI(d)64', m.group(1))
    found.append("".join(s or macro for s, macro in parts).replace("\\n", "\n"))

HEADER = ("BLEND-CHECK v1 app=rt1170_blend_check board=%s table=%u seed=0x%08x "
          "abi_check_blend=%d\n")
CASE = "CHECK case=%s%s crc=%08x expected=%08x count=%d result=%s\n"
EXPECTED = [
    "CHECK case=%s%s crc=00000000 expected=%08x count=0 result=fail\n",
    CASE,
    HEADER,
    "CHECK-DONE status=fail cases=0 failed=0\n",
    "CHECK-DONE status=%s cases=%u failed=%u\n",
]
if found != EXPECTED:
    sys.exit("the printk formats of src/main.c are not those the report reads: %r" % found)

seed = int(re.search(r"BLEND_CHECK_SEED (0x[0-9A-F]+)u", vectors).group(1), 16)
rows = []
for m in re.finditer(r'^\t\{"([^"]+)", (.*)\},$', vectors, flags=re.M):
    f = m.group(2).split(", ")
    rows.append((m.group(1), f[4] == "1", int(f[-2]), int(f[-1], 16)))
suffixes = re.findall(r'^\t\{"([^"]*)", \w+_dst,', main_c, flags=re.M)
cases = [(n, s, count, crc) for i, s in enumerate(suffixes)
         for n, subset, count, crc in rows if i == 0 or subset]
BOARD = "mimxrt1170_evk@B/mimxrt1176/cm7"


def log(name, wrong={}, abi=1):
    """wrong: case index -> (crc xor, count added)."""
    lines = ["# SYNTHETIC LOG made from vectors.h by the self-test: not a board log\n",
             "*** Booting Zephyr OS build v4.5.0 ***\n",
             "*** delaying boot by 45000ms (per build configuration) ***\n",
             HEADER % (BOARD, len(rows), seed, abi)]
    failed = 0
    for i, (n, s, count, crc) in enumerate(cases if abi else []):
        x, add = wrong.get(i, (0, 0))
        bad = bool(x or add)
        failed += bad
        lines.append(CASE % (n, s, crc ^ x, crc, count + add, "fail" if bad else "ok"))
    if abi:
        lines.append(EXPECTED[4] % ("fail" if failed else "ok", len(lines) - 4, failed))
    else:
        lines.append(EXPECTED[3])
    with open(d + "/" + name, "w", newline="") as f:
        f.write("".join(lines))
    return lines


good = log("good.log")
second = [i for i, (n, s, c, crc) in enumerate(cases) if s == ".dtcm"][0]
log("crc.log", wrong={1: (1, 0)})
log("two.log", wrong={0: (0, -1), second: (0x80000000, 0)})
log("abi.log", abi=0)
with open(d + "/figures", "w") as f:
    name, suffix, count, crc = cases[1]
    f.write("%d %d %d %s %08x %08x %d\n" % (len(cases), len(rows), len(cases) - len(rows),
                                          name + suffix, crc, crc ^ 1, count))
    name, suffix, count, crc = cases[second]
    f.write("%s %08x %08x %d\n" % (name + suffix, crc, crc ^ 0x80000000, count))


def write(name, lines):
    with open(d + "/" + name, "w", newline="", errors="surrogateescape") as f:
        f.write("".join(lines))


# One log per removed line; harmless = the line has no "CHECK".
with open(d + "/removed", "w") as f:
    for i, line in enumerate(good):
        write("removed-%d.log" % i, good[:i] + good[i + 1:])
        f.write("%d %s\n" % (i, "refused" if "CHECK" in line else "harmless"))

# Logs that must be refused: name -> lines.
head, first, done = 3, 4, len(good) - 1


def change(i, old, new):
    assert old in good[i], (good[i], old)
    return good[:i] + [good[i].replace(old, new, 1)] + good[i + 1:]


case_crc = "%08x" % cases[0][3]
refused = {
    "repeated-case": good[:first + 1] + good[first:],
    "repeated-header": good[:head + 1] + good[head:],
    "repeated-done": good + good[done:],
    "swapped": good[:first] + [good[first + 1], good[first]] + good[first + 2:],
    "two-runs": good + good,
    "restarted": good[:first + 5] + good,
    "cut-line": change(first, " result=ok", " result=o"),
    "garbled-mark": change(first, "CHECK", "CHFCK"),
    "garbled-name": change(first, "case=op", "case=0p"),
    "joined-lines": change(first, "\n", ""),
    "cut-done": good[:done] + [good[done][:-3]],
    "no-done": good[:done],
    "empty": [],
    "total-cases": change(done, "cases=%d" % len(cases), "cases=%d" % (len(cases) - 1)),
    "total-failed": change(done, "failed=0", "failed=1"),
    "total-status": change(done, "status=ok", "status=fail"),
    "table": change(head, "table=%d" % len(rows), "table=%d" % (len(rows) + 1)),
    "seed": change(head, "seed=0x%08x" % seed, "seed=0x%08x" % (seed ^ 1)),
    "expected": change(first, "expected=" + case_crc, "expected=%08x" % (cases[0][3] ^ 1)),
    "ok-wrong-crc": change(first, "crc=" + case_crc, "crc=%08x" % (cases[0][3] ^ 1)),
    "ok-wrong-count": change(first, "count=", "count=9"),
    "fail-all-equal": change(first, "result=ok", "result=fail"),
    "abi0-with-cases": change(head, "abi_check_blend=1", "abi_check_blend=0"),
}
for name, lines in refused.items():
    write("bad-%s.log" % name, lines)
with open(d + "/bad", "w") as f:
    f.write("".join(n + "\n" for n in refused))

# A console's line ends, time stamps, colours and noise change nothing.
noisy = ["[00:00:01.000] \x1b[0m" + x.rstrip("\n") + "\udcff\0\r\n" for x in good]
write("noisy.log", noisy)
EOF

python3 -I "$dir/gen.py" "$dir" "$app" || { echo "FAIL: generator" >&2; exit 1; }
{
    read -r total rows repeats name1 crc1 got1 count1
    read -r name2 crc2 got2 count2
} <"$dir/figures"

# run LOG [OPTION...]: sets status; stdout in $dir/out, stderr in $dir/err.
run() {
    log=$1
    shift
    python3 -I "$report" --date 2027-01-01 "$@" "$dir/$log" >"$dir/out" 2>"$dir/err"
    status=$?
}
expect() {
    [ "$status" -eq "$1" ] || fail "$2: exit $status, not $1: $(cat "$dir/err")"
    if [ "$1" -ne 0 ]; then
        [ ! -s "$dir/out" ] || fail "$2: output on stdout"
        [ -s "$dir/err" ] || fail "$2: no reason on stderr"
    fi
}
has() {
    grep -qF -- "$1" "$dir/out" || fail "$2: the report lacks: $1"
}
lacks() {
    ! grep -qF -- "$1" "$dir/out" || fail "$2: the report has: $1"
}
# The report of the log named $1 is the one of good.log but for that name.
same_as_good() {
    sed "s/^Log: $1\\.\$/Log: good.log./" "$dir/out" | cmp -s - "$dir/good.out" ||
        fail "$2: report differs"
}

run good.log
expect 0 good
cp "$dir/out" "$dir/good.out"
has "# RT1170 blend check, 2027-01-01" good
has 'Board target: `mimxrt1170_evk@B/mimxrt1176/cm7`.' good
has "**Verdict: pass.** All $total cases" good
has "| SDRAM | none | $rows | $rows | 0 |" good
has "| DTCM | \`.dtcm\` | $((repeats / 2)) | $((repeats / 2)) | 0 |" good
has "| OCRAM | \`.ocram\` | $((repeats / 2)) | $((repeats / 2)) | 0 |" good
lacks "## Failing cases" good

run good.log --ram
expect 0 ram
has "| OCRAM | none | $rows | $rows | 0 |" ram
lacks "| SDRAM |" ram

run crc.log
expect 0 crc
has "**Verdict: fail.** 1 of $total cases failed." crc
has "| $name1 | $crc1 | $got1 | $count1 | $count1 |" crc
[ "$(grep -cE '^\| [^|]+ \| [0-9a-f]{8} \|' "$dir/out")" -eq 1 ] ||
    fail "crc: not exactly one failing case"

run two.log
expect 0 two
has "**Verdict: fail.** 2 of $total cases failed." two
has "| $name2 | $crc2 | $got2 | $count2 | $count2 |" two

run abi.log
expect 0 abi
has "**Verdict: fail.** abi_check_blend=0" abi

run noisy.log
expect 0 noisy
same_as_good noisy.log noisy

removed=0
while read -r i kind; do
    removed=$((removed + 1))
    run "removed-$i.log"
    if [ "$kind" = refused ]; then
        expect 1 "line $i removed"
    else
        expect 0 "harmless line $i removed"
        same_as_good "removed-$i.log" "harmless line $i removed"
    fi
done <"$dir/removed"
# The synthetic marker, two lines of Zephyr, the header, the cases and the end.
[ "$removed" -eq $((total + 5)) ] || fail "$removed lines removed, not $((total + 5))"

while read -r name; do
    run "bad-$name.log"
    expect 1 "$name"
done <"$dir/bad"

run missing.log
expect 2 "missing log"
python3 -I "$report" "$dir/good.log" >"$dir/out" 2>"$dir/err"
status=$?
expect 2 "no --date"
python3 -I "$report" --date 2027-02-30 "$dir/good.log" >"$dir/out" 2>"$dir/err"
status=$?
expect 2 "bad date"

# The sources are read at run time: a copy of the script next to changed ones.
copy=$dir/tree/tests/board/rt1170_blend_check/src
mkdir -p "$copy" "$dir/tree/scripts"
cp "$report" "$dir/tree/scripts/"
cp "$app/main.c" "$app/vectors.h" "$copy/"
report=$dir/tree/scripts/rt1170-blend-check-report.py
run good.log
expect 0 "copied tree"
sed "s/0x$(echo "$crc1" | tr a-f A-F)}/0x00000001}/" "$app/vectors.h" >"$copy/vectors.h"
! cmp -s "$app/vectors.h" "$copy/vectors.h" || fail "the table was not changed"
run good.log
expect 1 "changed table"
cp "$app/vectors.h" "$copy/"
sed 's/p != 0 \&\& /p > 1 \&\& /' "$app/main.c" >"$copy/main.c"
run good.log
expect 2 "changed repeat rule"
rm "$copy/vectors.h"
run good.log
expect 2 "no vectors.h"

if [ "$fails" -ne 0 ]; then
    echo "$fails failure(s)" >&2
    exit 1
fi
echo "rt1170-blend-check-report: all tests passed ($total cases, $removed lines removed one at a time)"
