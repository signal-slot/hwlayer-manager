# RT1170 cm7: would merging neighbouring ranges make the cache clean after a sparse blend cheaper?

Host-only study, 2027-01-01. **Nothing here is measured, and the library is not
changed.** After a sparse blend a client can clean only the bytes that
`ce_blend_touched_ranges` names. Building that list is the expensive part
([`rt1170-sync-mem-expectation.md`](rt1170-sync-mem-expectation.md), section 5).
This page compares today's list with two cheaper algorithms.

**Portability and timing evidence only.** Nothing here counts toward M1 to M3 or
chooses the M3-06 third target; that choice stays with the owner.

Tags: **[C]** read from the compiled code: counted by running it in an emulator
without timing. **[T]** shown by the host test. **[I]** inferred: calculated or
assumed. **Every cost in cycles and every statement about which way is cheaper is
[I]** until `rt1170_sync_bench` has run on the board.

## 1. Result

- **Merging neighbouring runs helps only where set runs are side by side.** The
  list needs 11 % of today's instructions for a full overlay and 31 % for a solid
  block, but up to 6 % *more* than today for isolated runs and for an empty overlay
  **[C]**.
- **Most of the cost is the walk, not the missing merge.** Clipping once and
  reading the map a word at a time needs 1.4 to 24 % of today's instructions in
  every case **[C]**. In all twelve cases it gives exactly today's list **[C]**.
- **Joining ranges across a clear run** hardly changes the list's cost. It trades
  clean calls for cleaned lines, and pays only if a clean operation is cheap: the
  limit is between 4.7 and 100 cycles **[I]**.
- **Cleaning the whole D-cache is still expected to be cheapest** wherever the
  ranges hold 1024 lines or more. A cheaper list does not change that **[I]**.
- **No cache line is left out** by any candidate in about 180,000 cases **[T]**.

No adoption is recommended here. Section 6 says what the board must show first.

## 2. The algorithms

They are in
[`ranges_merge.rs`](../crates/composition-ffi/tests/ranges_merge.rs), in a module
that forbids `unsafe`. "Run" is 16 pixels, one bit of the coverage map; it is two
cache lines of 32 bytes when the destination row starts on a line.

| name | what it does |
|---|---|
| today | `write_ranges` in `composition-ffi`: tests one bit at a time and calls `touched_ranges` of `composition-blend` for every set run, then joins runs that turn out adjacent |
| `merge_runs` | the same code, but it first walks to the end of a stretch of set runs, and calls `touched_ranges` once per stretch |
| `merge_lines::<0>` | clips the rectangle once, finds stretches of set bits with count-trailing-zeros, calculates the offsets directly, and joins ranges whose cache lines touch |
| `merge_lines::<2>` | the same, but also joins ranges with at most two whole lines between them, that is one clear run |

**Touching lines hardly ever occur inside a row.** A clear run is 64 bytes, so at
least one whole line lies between its neighbours, however the row is aligned.
`merge_lines::<0>` therefore joins more than today only from the end of one row to
the start of the next, when the padding between them is small.

**Too few entries.** Today's list widens its last entry once it is full, and so
also names gaps that the blend did not write. To contain those lines too,
`merge_lines` counts the entries that today's list would have used and widens at
the same span. It could use its spare entries instead and name fewer unwritten
lines, but then it would not contain all of today's lines.

## 3. Is any line left out? [T]

`cargo test -p composition-ffi --test ranges_merge` compares each candidate with
the C function `ce_blend_touched_ranges`. For each of the eight word offsets that
a destination can have inside a line, the test fails if one line of today's list
is missing from the candidate's.

| test | cases |
|---|---|
| `every_small_map` | 92160: all 512 maps of 3 x 3 runs (the last run one pixel wide), starts inside a run, one-pixel rectangles, strides with and without padding, clipping right and below, 0 to 5 entries |
| `fixed_cases` | 6486: empty, full and alternating rows over three map words, rectangles outside a surface, empty surfaces, no map |
| `random_cases` | 80000: random sizes, strides, clipping and coverage; 4096 entries, 1 to 6 entries, none, and without a map |
| `the_comparison_notices_a_missing_line` | the comparison itself reports a missing first, middle and last line |

- **The test can fail.** Seven deliberate faults in the candidates were each
  rejected, among them a dropped last run, a skipped run, a lost row and widening
  by the candidate's own count.
- **Extra lines**, in `random_cases`:

| | ranges | lines, destination on a cache line | more than today | more than today, summed over the 7 other offsets |
|---|---|---|---|---|
| today | 77841 | 718303 | | |
| `merge_runs` | 77841, identical | 718303 | 0 | 0 |
| `merge_lines::<0>` | 73880 | 718303 | 0 | 768 |
| `merge_lines::<2>` | 57839 | 740761 | 22458 (3.1 %) | 128531 |

  `merge_lines` calculates lines from the start of the surface. If the surface does
  not start on a line it may join over a line that it takes for a touching one.
  That adds a line and never loses one.
- On a destination that starts on a line, `merge_lines::<2>` adds at most two lines
  for each range saved; the test asserts this.

## 4. Counts [C]

Instructions to build the list, for thumbv7em-none-eabihf: `write_ranges` or the
candidate, from its entry to its return, with the functions it calls. The first
eight cases are those of
[`rt1170_sync_bench`](../tests/board/rt1170_sync_bench/README.md). Four more have
the 960x540 geometry: every second run set (`alternate`), two of three set
(`pairs`), one run per row (`column`), and no map (`nomap`).

| case | today | `merge_runs` | `merge_lines::<0>` | `merge_lines::<2>` | % of today |
|---|---|---|---|---|---|
| `960x540-full` | 7885133 | 879176 | 107547 | 108626 | 11.1 / 1.4 / 1.4 |
| `960x540-block25` | 2465423 | 769556 | 75417 | 75956 | 31.2 / 3.1 / 3.1 |
| `960x540-text5` | 1024433 | 1056316 | 143577 | 145196 | 103.1 / 14.0 / 14.2 |
| `960x540-empty` | 658318 | 693421 | 43299 | 43299 | 105.3 / 6.6 / 6.6 |
| `256x256-full.ocram` | 1000248 | 157242 | 29275 | 29530 | 15.7 / 2.9 / 3.0 |
| `256x256-block25.ocram` | 315573 | 122680 | 22103 | 22230 | 38.9 / 7.0 / 7.0 |
| `256x256-text5.ocram` | 134297 | 139266 | 27111 | 27320 | 103.7 / 20.2 / 20.3 |
| `256x256-empty.ocram` | 86842 | 92221 | 13923 | 13923 | 106.2 / 16.0 / 16.0 |
| `960x540-alternate` | 4319513 | 4322216 | 1034727 | 1035266 | 100.1 / 24.0 / 24.0 |
| `960x540-pairs` | 5507513 | 3134216 | 702627 | 703166 | 56.9 / 12.8 / 12.8 |
| `960x540-column` | 780353 | 814376 | 77847 | 78386 | 104.4 / 10.0 / 10.0 |
| `960x540-nomap` | 126410 | 119935 | 17343 | 17882 | 94.9 / 13.7 / 14.1 |

**Check.** The whole call of `ce_blend_touched_ranges` takes 273 instructions more
than `write_ranges` with a map. In all eight shared cases it is exactly 34 below
`ranges-list` of the expectation page, section 4.2; those 34 are the app's wrapper.

Where the difference comes from, from the differences between cases **[I]**:

| instructions, about | today | `merge_runs` | `merge_lines::<0>` |
|---|---|---|---|
| a clear run | 20 | 21 | none of its own |
| a set run next to another | 243 | 24 | none of its own |
| an isolated set run, or the first run of a stretch | 246 | 245 | 62, again in each map word that the stretch enters |
| a row of 60 runs (two map words) | in the above | in the above | 80 |

**Code size:** `write_ranges` 846 bytes, `merge_runs` 868, `merge_lines` 870 and
874. Today and `merge_runs` also need `touched_ranges`, 912 bytes; `merge_lines`
does not call it.

## 5. Cost against cleaning the rectangle [I]

The rules are those of the expectation page, section 2: the floor is
`(I - B - T) / 2`, the question figure `I + 2 L + M + B`, in core cycles. Here the
question figure leaves out cache misses, so it is somewhat lower than there.

List only, floor / question figure:

| case | today | `merge_runs` | `merge_lines::<0>` | `merge_lines::<2>` |
|---|---|---|---|---|
| `960x540-full` | 3309412 / 11778557 | 347783 / 1110314 | 43507 / 163732 | 44046 / 164811 |
| `960x540-block25` | 1012927 / 3612947 | 298238 / 969914 | 30682 / 121882 | 30951 / 122421 |
| `960x540-text5` | 401242 / 1439717 | 417983 / 1405194 | 57232 / 211582 | 58041 / 213201 |
| `960x540-empty` | 247343 / 890546 | 264895 / 864083 | 17861 / 80049 | 17861 / 80049 |
| `256x256-full.ocram` | 419862 / 1494352 | 63384 / 210763 | 11942 / 45942 | 12069 / 46197 |
| `256x256-block25.ocram` | 129622 / 462541 | 48471 / 161354 | 8997 / 36720 | 9060 / 36847 |
| `256x256-text5.ocram` | 52740 / 189283 | 55324 / 186970 | 10967 / 43288 | 11071 / 43497 |
| `256x256-empty.ocram` | 32791 / 118102 | 35481 / 116819 | 5801 / 25985 | 5801 / 25985 |
| `960x540-alternate` | 1786342 / 6382337 | 1795793 / 6274874 | 407737 / 1380352 | 415836 / 1365231 |
| `960x540-pairs` | 2293942 / 8180537 | 1296293 / 4492874 | 277327 / 944572 | 282726 / 934851 |
| `960x540-column` | 298642 / 1073597 | 315923 / 1044434 | 31357 / 125392 | 31626 / 125931 |
| `960x540-nomap` | 53481 / 185832 | 50243 / 176652 | 6506 / 24390 | 6775 / 24929 |

### 5.1 Ranges against the rectangle

*c* is the cost of one clean operation in cycles: at least 2, assumed 20, not
known. A clean call costs 10 to 200 cycles on top. Dirty lines are written back by
every method and cancel. The table gives the *c* above which list and clean
together are cheaper than cleaning the rectangle row by row. The lower end uses the
list's floor, the upper end its question figure. "Never" means that the ranges hold
as many lines as the rectangle.

| case | ranges / lines: today, `merge_runs`, `merge_lines::<0>` | ranges / lines: `merge_lines::<2>` | today | `merge_runs` | `merge_lines::<0>` | `merge_lines::<2>` |
|---|---|---|---|---|---|---|
| `960x540-full` | 540 / 64800 | 540 / 64800 | never | never | never | never |
| `960x540-block25` | 270 / 16200 | 270 / 16200 | 19.7 to 74.3 | 5.0 to 19.9 | 0.0 to 2.5 | 0.0 to 2.5 |
| `960x540-text5` | 1620 / 3240 | 1620 / 3240 | 6.7 to 26.9 | 7.0 to 26.3 | 1.1 to 6.9 | 1.1 to 7.0 |
| `960x540-empty` | 0 / 0 | 0 / 0 | 2.2 to 13.7 | 2.4 to 13.3 | 0.0 to 1.2 | 0.0 to 1.2 |
| `256x256-full.ocram` | 1 / 8192 | 1 / 8192 | never | never | never | never |
| `256x256-block25.ocram` | 128 / 2048 | 128 / 2048 | 16.9 to 75.1 | 3.7 to 26.1 | 0.0 to 5.8 | 0.0 to 5.8 |
| `256x256-text5.ocram` | 210 / 420 | 210 / 420 | 5.6 to 24.3 | 5.9 to 24.0 | 0.2 to 5.5 | 0.2 to 5.5 |
| `256x256-empty.ocram` | 0 / 0 | 0 / 0 | 0.0 to 14.1 | 0.0 to 13.9 | 0.0 to 2.9 | 0.0 to 2.9 |
| `960x540-alternate` | 16200 / 32400 | 540 / 63720 | 60.0 to 294 | 60.3 to 290 | 17.4 to 139 | 385 to 1264 |
| `960x540-pairs` | 10800 / 43200 | 540 / 63720 | 111 to 474 | 64.8 to 303 | 17.6 to 139 | 262 to 866 |
| `960x540-column` | 540 / 1080 | 540 / 1080 | 4.7 to 16.8 | 5.0 to 16.4 | 0.5 to 2.0 | 0.5 to 2.0 |
| `960x540-nomap` | 540 / 64800 | 540 / 64800 | never | never | never | never |

- **Merging wins on solid content.** For `block25` the limit falls from 20 to 74
  down to 5 to 20 cycles with `merge_runs`, so at the assumed 20 the ranges would
  then win in SDRAM; in OCRAM it stays open (4 to 26). `pairs` also gains, but still needs 65 cycles or more.
- **Merging does nothing for, or slightly slows, isolated runs:** `text5`,
  `column`, `alternate` and `empty`. There is nothing to merge, and the look-ahead
  costs up to about one instruction per run.
- **The cheaper walk moves every limit that exists.** With `merge_lines::<0>` the
  ranges beat the rectangle from at most 7 cycles on in `block25`, `text5`, `empty`
  and `column`. In `alternate` and `pairs`, where at least half of the lines are
  written, it takes 17 to 139 cycles.
- **No list helps when the whole rectangle is written** (`full`, `nomap`): the
  lines are the same and the list comes on top. A client that knows its overlay is
  opaque should not build one.
- **Joining over a clear run** (`merge_lines::<2>`) saves one clean call for two
  more operations. In `alternate` and `pairs` it is cheaper than
  `merge_lines::<0>` only while *c* is below 4.7 (a call costs 10 cycles) to 100 (a
  call costs 200). In the other ten cases it joins nothing.

### 5.2 Ranges against the whole cache

`sys_cache_data_flush_all` has 1024 operations whatever the overlay. Ranges with
1024 lines or more can never beat it, whichever algorithm builds the list; that is
nine of the twelve cases. For the others, the *c* above which the ranges are
cheaper, with the same allowance as on the expectation page for the other dirty
lines that a whole clean writes back:

| case | today | `merge_runs` | `merge_lines::<0>` |
|---|---|---|---|
| `960x540-empty` | 212 to 870 | 229 to 844 | 0.0 to 78.2 |
| `256x256-text5.ocram` | 70.4 to 383 | 74.7 to 379 | 1.3 to 141 |
| `256x256-empty.ocram` | 19.8 to 115 | 22.4 to 114 | 0.0 to 25.4 |

So `merge_lines` could make the ranges the best method for a nearly empty overlay.
`merge_runs` could not: its limits are those of today.

## 6. What the board must show first

1. ***c***, from `flush-clean` of `rt1170_mem_bench`, and the cost of a clean call,
   from `ranges-flush` of `960x540-text5` (1620 calls) in `rt1170_sync_bench`. They
   decide the tables of section 5.
2. **`ranges-list` against its bounds.** If it is far from them, the instruction
   counts here do not predict time either.
3. **`all` against `rect` and `ranges-total`.** If `all` wins by as much as
   expected, a client that may clean the whole cache has no use for a cheaper list.
4. A candidate's own time. That needs a build of the library with it, which is not
   part of this study.

## 7. What would become stale if one were adopted

| what | `merge_runs` | `merge_lines` |
|---|---|---|
| [`rt1170-sync-mem-expectation.md`](rt1170-sync-mem-expectation.md): `ranges-list` and `ranges-total` in section 3, the list formula and counts in section 4, the orders and limits in section 5; and any script that holds those bounds | yes | yes |
| [`rt1170-blend-expectation.md`](rt1170-blend-expectation.md), section 12: the `clean` span of `360x640-premul` and the frame sums with it | yes | yes |
| [`precomposition-ffi-fill-stack.md`](precomposition-ffi-fill-stack.md): the stack depth of `ce_blend_touched_ranges` | yes | yes, and the call chain changes |
| board figures of `ranges-list`, `ranges-total` and the frame bench's `clean`, if taken before | yes, measure again | yes, measure again |
| `composition_engine.h` and the doc comment: "one per written span of a row, adjacent ones merged" | no | yes, when ranges are joined over unwritten bytes |
| [`blend_ranges_ffi.rs`](../crates/composition-ffi/tests/blend_ranges_ffi.rs), which requires the list of `composition_blend::touched_ranges`, and [`mps2_an500_ranges_check`](../tests/board/mps2_an500_ranges_check/README.md), which compares on an emulated core | no, the list is identical | wherever ranges are joined over unwritten bytes |

Two more points about `merge_lines`:

- **It puts a line size of 32 bytes into a library that has none today.** The
  word-wise walk does not need it: joining only adjacent ranges would keep today's
  list and the header's wording. That variant was not written or counted.
- **A joined range names bytes that were not written.** That is harmless for a
  clean. It is not harmless for an invalidate or for copying the ranges out of a
  shadow buffer. Today's list has the same property once it is full.

## 8. Method, and how to repeat the counts

Library and candidates at commit `5ef07f7c3e5b`; the library is that of
`3d655be2d3c4`. `rustc 1.100.1 (20ddd0171 2026-11-25)`, release profile, Zephyr SDK
1.0.1 binutils, unicorn 2.1.3.

- The candidates are cut out of the test file, so what is counted is what is
  tested. The script also checks that each list covers today's lines, and that
  `merge_runs` and `merge_lines::<0>` give today's list in these cases.
- An `ldrd` counts as one load, and a predicated instruction always counts.
- The candidates return an ordinary list of initialised entries, and today's
  function writes uninitialised ones. This is assumed not to matter.
- The emulator has no cache and no timing. A different compiler changes the counts.
- There are 16384 entries, so that `alternate` (16200 ranges) is not widened. The
  board app has 4096.

With `REPO` the repository and `W` an empty directory outside it, put the files
below in place as `$W/Cargo.toml` (with `$REPO` written out), `$W/head.rs`,
`$W/count.py` and `$W/go.sh`:

```sh
mkdir -p $W/src
python3 -m venv $CONNECTED_DEPS_DIR/unicorn-venv
$CONNECTED_DEPS_DIR/unicorn-venv/bin/pip install unicorn==2.1.3
REPO=$REPO W=$W bash $W/go.sh
```

It prints, per case and version, the instructions, branches, `it` instructions,
loads and multiplies, the floor and question figure of the list, the ranges, the
lines cleaned, and the floor and instructions of cleaning them (10 + 27 per range +
5 per line, which reproduces `ranges-flush` of the expectation page).

`go.sh`:

```sh
set -e
T=$ZEPHYR_SDK_INSTALL_DIR/gnu/arm-zephyr-eabi/bin/arm-zephyr-eabi
{ cat $W/head.rs; sed -n '/^\/\/ candidates: begin/,/^\/\/ candidates: end/p' $REPO/crates/composition-ffi/tests/ranges_merge.rs; } > $W/src/lib.rs
cd $W
CARGO_TARGET_DIR=$W/t cargo build --release --target thumbv7em-none-eabihf
$T-ld --gc-sections -Ttext=0x10000 -e ce_blend_touched_ranges -u runs -u lines0 -u lines2 -o count.elf t/thumbv7em-none-eabihf/release/libcount.a
$T-objdump -d --no-show-raw-insn count.elf > count.s
$T-nm -S --size-sort count.elf
$CONNECTED_DEPS_DIR/unicorn-venv/bin/python count.py count.elf count.s
```

`Cargo.toml`:

```toml
[package]
name = "count"
version = "0.0.0"
edition = "2021"
[lib]
crate-type = ["staticlib"]
[dependencies]
composition-blend = { path = "$REPO/crates/composition-blend" }
composition-ffi = { path = "$REPO/crates/composition-ffi", default-features = false }
[workspace]
```

`head.rs`:

```rust
#![no_std]
extern crate composition_ffi; // ce_blend_touched_ranges
use candidates::{merge_lines, merge_runs, Geometry, Range};
use composition_blend::Rect;
#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! { loop {} }
macro_rules! entry { ($($name:ident = $f:expr;)*) => { $(
    /// a: dst w h stride, src w h, rect x y w h, pos x y, map words (0: no map), room
    #[no_mangle]
    pub unsafe extern "C" fn $name(a: &[u32; 13], map: *const u32, out: *mut Range) -> usize {
        let g = Geometry { dst: (a[0], a[1], a[2]), src: (a[3], a[4]),
            rect: Rect { x: a[5], y: a[6], w: a[7], h: a[8] }, pos: (a[9], a[10]) };
        let map = (a[11] != 0).then(|| core::slice::from_raw_parts(map, a[11] as usize));
        $f(&g, map, core::slice::from_raw_parts_mut(out, a[12] as usize)).unwrap_or(usize::MAX)
    } )* } }
entry! { runs = merge_runs; lines0 = merge_lines::<0>; lines2 = merge_lines::<2>; }
```

`count.py`:

```python
# usage: count.py ELF LISTING
import re, struct, sys
from unicorn import *
from unicorn.arm_const import *
elf = open(sys.argv[1], "rb").read()
sym, ins = {}, {}
for l in open(sys.argv[2]):
    if m := re.match(r"([0-9a-f]+) <(.+)>:$", l): sym[m[2]] = int(m[1], 16)
    elif m := re.match(r"\s*([0-9a-f]+):\t([a-z]\S*)\s*([^@]*)", l):
        op, arg = m[2].split(".")[0], m[3]
        load = op.startswith(("ldr", "ldm", "pop"))
        jump = re.match(r"(b|bl|bx|blx|cbn?z|tb[bh]|b(eq|ne|cs|cc|mi|pl|vs|vc|hi|ls|ge|lt|gt|le))$", op) or load and "pc" in arg and "[pc" not in arg
        ins[int(m[1], 16)] = (1, bool(jump), op[:2] == "it", load, bool(re.match("mul|ml[as]|[us]m(ul|la)l", op)))
u = Uc(UC_ARCH_ARM, UC_MODE_THUMB | UC_MODE_MCLASS); u.ctl_set_cpu_model(UC_CPU_ARM_CORTEX_M7)
u.mem_map(0, 1 << 20); u.mem_map(0x20000000, 1 << 20)
for i in range(struct.unpack_from("<H", elf, 44)[0]):
    t, off, va, _, n = struct.unpack_from("<5I", elf, struct.unpack_from("<I", elf, 28)[0] + 32 * i)
    if t == 1 and n: u.mem_write(va, elf[off:off + n])
ARG, MAP, OUT, SP, END, ROOM = 0x20000000, 0x20001000, 0x20020000, 0x200F0000, 0xFFF00, 16384
def at(part):
    found = [a for s, a in sym.items() if part in s]
    assert len(found) == 1, part + " was inlined"
    return found[0]
hits = {}
def block(_, a, n, __): hits[a, n] = hits.get((a, n), 0) + 1
def run(f, regs, stack=(), at=None):
    """Instructions, branches, IT, loads, multiplies of `f` up to its return; of the function at `at` inside it if given."""
    u.reg_write(UC_ARM_REG_SP, SP); u.reg_write(UC_ARM_REG_LR, END | 1)
    u.mem_write(SP, struct.pack(f"<{len(stack)}I", *stack))
    for r, v in zip((UC_ARM_REG_R0, UC_ARM_REG_R1, UC_ARM_REG_R2, UC_ARM_REG_R3), regs): u.reg_write(r, v)
    pc, end = sym[f], END
    if at:
        u.emu_start(pc | 1, at); pc, end = at, u.reg_read(UC_ARM_REG_LR) & ~1
    hits.clear(); u.ctl_flush_tb(); h = u.hook_add(UC_HOOK_BLOCK, block)
    u.emu_start(pc | 1, end); u.hook_del(h)
    s = [0] * 5
    for (a, n), c in hits.items():
        for i in range(a, a + n, 2):
            if i in ins: s = [x + c * y for x, y in zip(s, ins[i])]
    if at: u.emu_start(end | 1, END)
    return s, u.reg_read(UC_ARM_REG_R0)
def text5(x, y): return (y // 20 * 3 + x) % 10 == 0 and y % 20 < 10
def ovl(w, h): return {
    "full": lambda x, y: True,
    "block25": lambda x, y: w // 4 <= x * 16 < w // 4 + w // 2 and h // 4 <= y < h // 4 + h // 2,
    "text5": text5, "empty": lambda x, y: False}
big = ((1920, 1080, 1920), 960, 540, (480, 270)); small = ((256, 256, 256), 256, 256, (0, 0))
cases = [("960x540-" + n, big, f) for n, f in ovl(960, 540).items()]
cases += [("256x256-" + n + ".ocram", small, f) for n, f in ovl(256, 256).items()]
cases += [("960x540-alternate", big, lambda x, y: x % 2 == 0), ("960x540-pairs", big, lambda x, y: x % 3 != 2),
          ("960x540-column", big, lambda x, y: x == 30), ("960x540-nomap", big, None)]
print("case version I B T L M floor question ranges lines flush_floor flush_I")
for name, (dst, w, h, pos), f in cases:
    per = (-(-w // 16) + 31) // 32
    words = [sum(1 << b for b in range(32) if k * 32 + b < w // 16 and f(k * 32 + b, y)) for y in range(h) for k in range(per)] if f else []
    u.mem_write(MAP, struct.pack(f"<{len(words)}I", *words))
    dpx, spx = 0x80000000, 0x90000000
    u.mem_write(ARG, struct.pack("<5I5I7IHBx", dpx, dst[2] * dst[1], *dst, spx, w * h, w, h, w, 0x34325258, 0, 0, w, h, *pos, 0xFFFF, 1))
    u.mem_write(ARG + 0x100, struct.pack("<13I", *dst, w, h, 0, 0, w, h, *pos, len(words), ROOM))
    c = "ce_blend_touched_ranges", (ARG, ARG + 20, ARG + 40, MAP if words else 0), (len(words), OUT, ROOM)
    mine = (ARG + 0x100, MAP, OUT)
    base = None
    for v, call in (("whole-call", lambda: run(*c)), ("today", lambda: run(*c, at=at("12write_ranges"))), ("runs", lambda: run("runs", mine, at=at("10merge_runs"))),
                    ("lines0", lambda: run("lines0", mine, at=at("11merge_linesKj0_"))), ("lines2", lambda: run("lines2", mine, at=at("11merge_linesKj2_")))):
        u.mem_write(OUT, b"\xff" * (ROOM * 8)); s, n = call()
        assert n < ROOM or v == "today", (v, hex(n))
        if v == "today": n = base[0]
        r = [struct.unpack("<2I", u.mem_read(OUT + 8 * i, 8)) for i in range(n)]
        cover = {l for o, k in r for l in range(o // 32, -(-(o + k) // 32))}
        if v == "whole-call": base = n, cover, r
        assert cover >= base[1] and (v not in ("runs", "lines0") or r == base[2])
        ops = sum(-(-(o + k) // 32) - o // 32 for o, k in r)
        I, B, T, L, M = s
        print(name, v, *s, int((I - B - T) / 2), I + 2 * L + M + B, n, ops, int((7 + 21 * n + 4 * ops) / 2), 10 + 27 * n + 5 * ops)
```
