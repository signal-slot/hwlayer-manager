# Presented composed frames that took extra or fewer refresh periods

Written 2027-01-01 for plan #505, item `late-frames-analysis`, from the committed logs of the six
`docs/observed/presented-compose-*-2026-12-31` pages. No board was contacted and nothing was run on one.

**A CPU blend is not hardware composition.** This is non-milestone timing evidence and never counts toward M1, M2 or M3.

Tags: **observed 2026-12-31** (read from the logs, or a count or statistic of the logged values), **inferred** (a
difference between records, a comparison with the refresh period, or a conclusion), **read from source**,
**not measured**. All times are in µs unless said otherwise.

## Result in short

- Nine of the ten composed sets have no frame with fewer periods than usual, and six of the ten have no frame with
  more (observed 2026-12-31). Those with more: NanoPC-T6 A76 (633 of 1495; it also has 197 with fewer), STM32MP257F-DK (28), OK3572-C A73 (1),
  reTerminal (1).
- In those, the part that was longer is mostly the **blend**: 616 of 633 (T6 A76), 27 of 28 plus one either way
  (STM32MP257F-DK), 1 of 1 (reTerminal), and the one OK3572-C A73 frame (inferred). **Why** the blend was longer: cause
  not measured.
- A second, separate effect: some frames take one period more than commit return time predicts. They returned at most
  0.26 ms before the predicted boundary (Raspberry Pi 5: at most 56 µs; T6 A76: at most 257 µs) (inferred). Where
  before `flip_ns` the real cut-off lies: not measured.
- The Raspberry Pi 5 under `performance` needs a median frame 90 µs shorter to return before the 6th boundary of
  `flip_ns`, and more than that to make the flip (inferred).

## Method

- `R` = 1000000000 / 60000 = 16666.667 µs for every set (`refresh_mhz=60000`, observed 2026-12-31). The board pages
  use 16666; that shifts a boundary by a few µs and can move frames that lie on it.
- Submission 1 (modeset) of each run is left out. Submission 2 is **kept**, unlike in the tables of
  [`presented-frame-terms.py`](../scripts/presented-frame-terms-README.md), so a set of 5 runs has 1495 frames.
- `ready` = `flip_to_commit + commit_us`: previous flip to commit return. `predicted` = `ceil(ready / R)`, at least 1.
- **Usual** count `n`: the most frequent `flip_seq_diff` of the set. **Outliers**: more or fewer than `n`.
- **Which part was longer** (shorter, for fewer): one part (`blend`, `commit_rest`, `flip_to_commit`) is replaced by its
  median over the usual frames. The part is named if that alone brings the prediction back to `n`. If no part does, it is
  "neither". A frame whose observed count is not the predicted one is "not from ready time" (all inferred).
- **Margin**: the smallest `return_to_flip` among frames with observed = predicted. It is measured to `flip_ns`, which
  on vc4 and LTDC is the end of the vertical blank ([flip-time source](presented-frame-flip-time-source.md) §3, read from
  source). So it is not the setup time `g`.
- **Shorter by**: `ready - (n-1) R` of a usual frame is how much shorter it must be to return before the boundary one
  period earlier, by `flip_ns`. Making the flip needs more, by the unmeasured cut-off (on vc4 and LTDC probably about
  one blank, 0.667 ms, more; inferred, same page §9).
- Not passed: `bench-*.log`, `smoke.log`, `lease-primary-only.log` (failed) and the SL1680 `control-run1.log` (failed).

## Every set

Frames and `flip_seq_diff` are observed 2026-12-31; the other columns are inferred. "Over / under predicted" counts
observed more / fewer periods than `predicted`.

| Board, set | frames | usual diff (times) | more | fewer | over / under predicted | margin | shorter by for `n-1`: median (min to max) |
|---|---|---|---|---|---|---|---|
| Raspberry Pi 5, `asfound` | 1495 | 7 (1495) | 0 | 0 | 7 / 0 | 11134 | 1779 (-40 to 5534) |
| Raspberry Pi 5, `perf` | 1495 | 7 (1495) | 0 | 0 | 167 / 0 | 11141 | 90 (-56 to 6187) |
| Raspberry Pi 5, control | 598 | 1 (598) | 0 | 0 | 0 / 0 | 16005 | none: 1 is the least |
| NanoPC-T6, `a76` | 1495 | 9 (665) | 633 | 197 | 217 / 0 | 33 | 178 (-257 to 16407) |
| NanoPC-T6, `a55` | 1495 | 8 (1495) | 0 | 0 | 0 / 0 | 4038 | 2619 (1891 to 12622) |
| NanoPC-T6, control | 598 | 1 (598) | 0 | 0 | 0 / 0 | 15152 | none |
| OK3572-C, `a73` | 1495 | 9 (1494) | 1 | 0 | 0 / 0 | 292 | 13141 (12687 to 16375) |
| OK3572-C, `a53` | 1495 | 10 (1495) | 0 | 0 | 0 / 0 | 11092 | 1819 (1294 to 5580) |
| OK3572-C, control | 598 | 1 (598) | 0 | 0 | 0 / 0 | 13682 | none |
| Luna SL1680, `master` | 1495 | 8 (1495) | 0 | 0 | 0 / 0 | 8901 | 5320 (5078 to 6897) |
| Luna SL1680, `lease` | 1495 | 8 (1495) | 0 | 0 | 0 / 0 | 9723 | 5299 (5051 to 6214) |
| STM32MP257F-DK, `perf` | 1495 | 11 (1467) | 28 | 0 | 0 / 0 | 1111 | 6441 (5284 to 15012) |
| STM32MP257F-DK, control | 598 | 1 (598) | 0 | 0 | 0 / 0 | 2197 | none |
| reTerminal CM4, `asfound` | 1495 | 8 (1494) | 1 | 0 | 0 / 0 | 2758 | 4840 (2831 to 13904) |
| reTerminal CM4, control | 598 | 1 (598) | 0 | 0 | 0 / 0 | 12665 | none |

The composed sets are the ten without "control". A negative minimum is a frame that returned before the `n-1`
boundary and still took `n`: the over-predicted frames.

## Outlier groups and their causes

### Frames that took more periods than predicted (commit returned just before a boundary)

| Set | frames | observed - predicted | `predicted R - ready`: min / median / max | smallest of the same among observed = predicted | cause |
|---|---|---|---|---|---|
| Pi 5 `asfound` | 7 | 1 | 6 / 14 / 40 | 11132 | returned too close to the boundary; where the cut-off lies: not measured |
| Pi 5 `perf` | 167 | 1 | 0 / 17 / 56 | 10479 | as above |
| T6 `a76` | 217 | 1 | 4 / 90 / 257 | 59 (78 such frames are at or below 257) | as above; the cut-off is not sharp, why: cause not measured |

Submissions, Pi 5 `asfound`: run 1: 117, 195; run 2: 205; run 3: 43; run 4: 25, 91; run 5: 5. No recurrence and no fixed
spacing. Pi 5 `perf`: 44, 26, 28, 32 and 37 frames in runs 1 to 5. T6 `a76`: 19, 46, 52, 50, 50. Of the T6 frames, 8 are also
"more" outliers below (observed 2026-12-31, inferred).

On vc4 the event is sent at the start of the blank and `flip_ns` is its end (read from source), so a cut-off about
0.667 ms before `flip_ns` would explain the Pi 5 rows (inferred; the logs have no frame between 56 µs and 10 ms before
the boundary, so they cannot place it). VOP2 stamps a clock reading at the interrupt, and no such offset is known.

**The Pi 5 step from 7 to 6.** Under `performance` the median `ready` is 100089 µs, 89 µs past `6 R` (100000).
Returning 90 µs earlier would pass the timestamp boundary. The frames above show that up to 56 µs before a boundary is
still too late, and with a cut-off one blank early the median frame would have to be about 0.76 ms shorter (inferred;
not measured).

### More or fewer periods than usual

| Set, group | frames | which part (counts) | median blend / commit_rest / flip_to_commit: group; usual | blend range | cause |
|---|---|---|---|---|---|
| T6 `a76`, more (10, 11) | 633 | blend 616; blend or flip_to_commit 9; not from ready time 8 | 162606 / 104 / 3618; 130693 / 91 / 2717 | 146014 to 170197 | longer blend; why it was longer: cause not measured |
| T6 `a76`, fewer (6, 7, 8) | 197 | blend 141; blend or flip_to_commit 1; neither 55 | 130333 / 76 / 2615; as above | 81921 to 130552 | shorter blend (142), why: cause not measured; the 55 "neither": cause not measured |
| STM32MP257F-DK, more (12, 13, 14) | 28 | blend 27; blend or flip_to_commit 1 | 186592 / 289 / 5637; 167425 / 270 / 5359 | 171862 to 214835 | longer blend; why: cause not measured |
| OK3572-C `a73`, more (10) | 1 | blend or flip_to_commit | 145173 / 201 / 4665; 141678 / 199 / 4565 | 145173 | blend 3.5 ms longer; why: cause not measured |
| reTerminal `asfound`, more (9) | 1 | blend | 133701 / 283 / 7225; 115804 / 199 / 5506 | 133701 | blend 17.9 ms longer; why: cause not measured |

The 55 T6 "neither" frames are not explained by one part; the usual frames themselves have a median `ready` only 178 µs
past `8 R`, so small differences decide between 8 and 9 (inferred).

T6 `a76` blend by count (observed 2026-12-31):

| `flip_seq_diff` | 6 | 7 | 8 | 9 | 10 | 11 |
|---|---|---|---|---|---|---|
| frames | 44 | 2 | 151 | 665 | 323 | 310 |
| blend median (min to max) | 82199 (81921 to 83060) | 112870 (112245 to 113495) | 130361 (129680 to 130552) | 130693 (130288 to 146947) | 153568 (146014 to 163632) | 168487 (162552 to 170197) |

The [T6 page](observed/presented-compose-nanopc-t6-2026-12-31.md) sampled cpu4 at 2400000 kHz in all 243 samples, about
one a second; the memory clock is not measured. The cause of this spread: cause not measured.

## Submission numbers and recurrence

Observed 2026-12-31.

- **OK3572-C `a73`**: run 2, submission 22. **reTerminal**: run 2, submission 143. One frame each; nothing recurs.
- **STM32MP257F-DK** (all "more"):

  | run | submissions | spacing |
  |---|---|---|
  | 1 | 6, 19, 30, 31, 56, 109, 148, 149, 220 | 13, 11, 1, 25, 53, 39, 1, 71 |
  | 2 | 3, 4, 25, 60 | 1, 21, 35 |
  | 3 | 3, 4, 44, 59, 265 | 1, 40, 15, 206 |
  | 4 | 3, 4, 59, 60, 122, 287 | 1, 55, 1, 62, 165 |
  | 5 | 3, 4, 60, 144 | 1, 56, 84 |

  Submissions 3 and 4 recur in runs 2 to 5, and 59 or 60 in runs 2 to 5. There is no fixed spacing otherwise. Cause of
  the recurrence: cause not measured.
- **NanoPC-T6 `a76`**: 830 outliers; the per-run lists are printed by the command below. Submissions that are outliers
  in 1, 2, 3, 4, 5 of the 5 runs: 42, 69, 93, 69, 19. Outliers falling at random at the same rate would give about 32,
  81, 101, 63, 16 (inferred), so no recurring submission or fixed spacing is evident.

## Commands

From the repository root. The first block prints the script's own tables (which leave submission 2 out) per set; the
second computes every figure on this page.

```sh
for set in rpi5:asfound rpi5:perf rpi5:control nanopc-t6:a76 nanopc-t6:a55 nanopc-t6:control \
    ok3572-c:a73 ok3572-c:a53 ok3572-c:control sl1680:master sl1680:lease \
    stm32mp257f-dk:perf stm32mp257f-dk:control reterminal:asfound reterminal:control; do
  python3 -I scripts/presented-frame-terms.py --refresh-us 16666.667 \
    docs/observed/presented-compose-${set%:*}-2026-12-31/${set#*:}-run[0-9].log
done
```

```sh
python3 -I - <<'EOF'
import collections, glob, importlib.util, math, statistics, sys
spec = importlib.util.spec_from_file_location("t", "scripts/presented-frame-terms.py")
t = importlib.util.module_from_spec(spec); spec.loader.exec_module(t)
R = 1000000000 / 60000
PARTS = ("blend", "commit_rest", "flip_to_commit")
def ranges(n):
    out = []
    for x in n:
        if out and x == out[-1][1] + 1: out[-1][1] = x
        else: out.append([x, x])
    return ",".join(str(a) if a == b else "%d-%d" % (a, b) for a, b in out)
def med(rows, k): return statistics.median(r[2][k] for r in rows)
for board, sets in (("rpi5", "asfound perf control"), ("nanopc-t6", "a76 a55 control"),
        ("ok3572-c", "a73 a53 control"), ("sl1680", "master lease"),
        ("stm32mp257f-dk", "perf control"), ("reterminal", "asfound control")):
    for s in sets.split():
        rows = []
        for path in sorted(glob.glob("docs/observed/presented-compose-%s-2026-12-31/%s-run[0-9].log" % (board, s))):
            log = t.clm.read(path)
            for (run, sub), f in sorted(log.frames.items()):
                if sub == 1 or not f.get("times_record"): continue
                v = t.split(f, log.frames.get((run, sub - 1)), f.get("composed_record", False), R)[0]
                v["blend"] = v["blend"] or 0
                rows.append((path.rsplit("-", 1)[1][:-4], sub, v))
        d = collections.Counter(r[2]["flip_seq_diff"] for r in rows)
        n = d.most_common(1)[0][0]
        usual = [r for r in rows if r[2]["flip_seq_diff"] == n]
        more = [r for r in rows if r[2]["flip_seq_diff"] > n]
        few = [r for r in rows if r[2]["flip_seq_diff"] < n]
        made = [r for r in rows if r[2]["flip_seq_diff"] == r[2]["predicted_periods"]]
        ready = lambda r: r[2]["flip_interval"] - r[2]["return_to_flip"]
        short = [ready(r) - (n - 1) * R for r in usual]
        print("== %s %s: frames %d, diff %s" % (board, s, len(rows), dict(sorted(d.items()))))
        print(" predicted vs observed: equal %d, more %d, fewer %d" % (len(made),
            sum(r[2]["flip_seq_diff"] > r[2]["predicted_periods"] for r in rows),
            sum(r[2]["flip_seq_diff"] < r[2]["predicted_periods"] for r in rows)))
        print(" margin (min return_to_flip, predicted==observed): %d" % min(r[2]["return_to_flip"] for r in made))
        if n > 1: print(" shorter for n-1, usual frames, us: min %d median %d max %d" % (min(short), statistics.median(short), max(short)))
        print(" usual medians: " + " ".join("%s %d" % (k, med(usual, k)) for k in PARTS))
        for name, group, sign in (("more", more, 1), ("fewer", few, -1)):
            if not group: continue
            why = collections.Counter()
            for r in group:
                v = r[2]
                if v["predicted_periods"] != v["flip_seq_diff"]: why["not from ready time"] += 1; continue
                ok = []
                for k in PARTS:
                    p = math.ceil((ready(r) - (v[k] - med(usual, k))) / R)
                    if (p <= n if sign > 0 else p >= n): ok.append(k)
                why["+".join(ok) or "none alone"] += 1
            print(" %s: %d; part that alone restores the usual count: %s" % (name, len(group), dict(why)))
            print("  medians: " + " ".join("%s %d" % (k, med(group, k)) for k in PARTS))
            print("  blend range %d..%d" % (min(r[2]["blend"] for r in group), max(r[2]["blend"] for r in group)))
        odd = more + few
        if odd:
            seen = collections.Counter(r[1] for r in odd)
            for run in sorted({r[0] for r in odd}):
                m = sorted(r[1] for r in more if r[0] == run); f = sorted(r[1] for r in few if r[0] == run)
                print("  %s more(%d): %s" % (run, len(m), ranges(m)))
                if f: print("  %s fewer(%d): %s" % (run, len(f), ranges(f)))
                a = sorted(m + f)
                if len(a) < 40: print("  %s spacing: %s" % (run, [y - x for x, y in zip(a, a[1:])]))
            print("  submissions in >=3 runs: %s" % ranges(sorted(k for k, c in seen.items() if c >= 3)) if len(odd) < 100 else "  runs per submission: %s" % dict(sorted(collections.Counter(seen.values()).items())))
        over = [r for r in rows if r[2]["flip_seq_diff"] > r[2]["predicted_periods"]]
        if over:
            slack = [r[2]["predicted_periods"] * R - ready(r) for r in over]
            print(" over prediction: %d, observed-predicted %s, slack us min %d median %d max %d" % (len(over),
                dict(collections.Counter(r[2]["flip_seq_diff"] - r[2]["predicted_periods"] for r in over)),
                min(slack), statistics.median(slack), max(slack)))
            rest = [r[2]["predicted_periods"] * R - ready(r) for r in made]
            print("  smallest slack of predicted==observed: %d; their count with slack <= max above: %d" % (min(rest), sum(x <= max(slack) for x in rest)))
            for run in sorted({r[0] for r in over}):
                m = sorted(r[1] for r in over if r[0] == run)
                print("  %s over(%d)%s" % (run, len(m), ": " + ranges(m) if len(m) < 20 else ""))
        if board == "nanopc-t6" and s == "a76":
            for k in sorted(d):
                g = [r[2]["blend"] for r in rows if r[2]["flip_seq_diff"] == k]
                print("  diff %d: %d frames, blend min %d median %d max %d" % (k, len(g), min(g), statistics.median(g), max(g)))
        if board == "nanopc-t6" and s == "a76":
            q = len(odd) / len(rows); c = collections.Counter(r[1] for r in odd)
            print("  expected submissions in k of 5 runs if outliers fell at random: %s" % " ".join(
                "%d:%.0f" % (k, 298 * math.comb(5, k) * q ** k * (1 - q) ** (5 - k)) for k in range(1, 6)))
EOF
```
