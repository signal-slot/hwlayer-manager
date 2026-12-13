# STM32MP257F-DK: A4 lease-loss repeated 25 times at `355baf17`, observed 2026-12-12

## Purpose

On 2026-12-08 at `eee299cb`, row A4 (lease loss) failed 4 times out of 4 on this
board with `VERDICT revoke FAIL buffer 2 released after the revocation but was not on
screen` (`on_screen=3,6`, `released=2,5,3,6`), reported to plan 461 — observed
2026-12-08 ([`stm32mp257-board-scenarios-2026-12-08.md`](stm32mp257-board-scenarios-2026-12-08.md)).
On 2026-12-11 at `73af7b2` it passed in the only A4 run of that session — observed
2026-12-11 ([`board-regression-stm32mp257f-dk-2026-12-11.md`](board-regression-stm32mp257f-dk-2026-12-11.md),
section "A4 lease-loss: the 2026-12-08 FAIL did not recur"). This page repeats row A4
alone, with `--trace`, 25 times at the current `main` to find out whether the FAIL is
intermittent or gone.

Portability evidence only: it never counts toward M1, M2 or M3.

Tags: **observed 2026-12-12** (seen in this session; host `date -u`), **observed
2026-12-08 / 2026-12-11** (quoted from the named page), **read from source** (file
named), **inferred** (a conclusion, not seen), **not measured**.

## Commits used

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `355baf17` (`355baf17a8ad`, tip of `main` this item started from) | observed 2026-12-12 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at that commit, static `aarch64-unknown-linux-musl`, 1743624 bytes, build 03:41:36-03:41:53 UTC | observed 2026-12-12 |
| Runner | `scripts/board-scenarios.sh` and `scripts/display-guard.sh` of the same commit | observed 2026-12-12 |
| `eee299cb` | **not run**: no run at `355baf17` failed, and the item runs `eee299cb` only if one does (see "Why eee299cb was not run") | observed 2026-12-12 |

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Board | STM32MP257F-DK, ST OpenSTLinux Starter Package image (as in the lease description) | observed 2026-12-12 |
| Kernel | `6.6.129` (`uname -r`), as on 2026-12-08 and 2026-12-11 | observed 2026-12-12 |
| DRM | `/dev/dri/card0`, driver `stm`; kernel lease of connector 32 `HDMI-A-1`, CRTC 41, primary 34, overlays 42,49, `objects=5`; every run used planes 34 (bottom) and 42 (top), `1920x1080@60` | observed 2026-12-12 (each `revoke.log`) |
| User | root (the lease's ssh login) | observed 2026-12-12 |
| Host times (UTC) | files copied 03:42:02; display stop 03:42:07; runs 03:42:10-03:44:05; KVM attempt 03:44:16-03:44:17; results fetched and restore about 03:44:25; work directory removed 03:44:36; final check 03:44:46 | observed 2026-12-12 |
| Board clock | not NTP-synchronised: it printed `Tue Dec 8 23:13:28 UTC 2026` at host 2026-12-12 about 03:41:30 (about 3 days 4 h 28 min behind, as on 2026-12-11). Every `host_start=`/`host_end=` in the logs is board-clock time | observed 2026-12-12 |
| Board files | harness, `board-scenarios.sh` and `display-guard.sh` in one `mktemp -d` directory under `/tmp`, removed at the end | observed 2026-12-12 |
| Console, reset | not used: the board answered over ssh throughout. No reboot | observed 2026-12-12 |

No package was installed and no module was loaded. No DRM, udev, seat or boot
configuration was changed. — observed 2026-12-12.

## Method

The method of the 2026-12-11 page ("Method"), with `--rows A4` only and one runner
invocation per run (the runner has no repeat option — read from source,
`scripts/board-scenarios-README.md`). No `--hook`, so A4 gets no `--pre-revoke-ms`
hold (read from source, `scripts/board-scenarios.sh`, `a4_pre` is used only with a
hook). The three extra A4-only FAIL runs of 2026-12-08 are recorded as
`--rows A4 --trace` (observed 2026-12-08); `eee299cb`'s runner has no
`--pre-revoke-ms` at all (read from source, `git show eee299cb:scripts/board-scenarios.sh`). The ssh destination is written
as `<board>`, the board work directory as `$W`:

```
# host
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
ssh <board> -- 'ls -a /tmp'; ssh <board> -- 'mktemp -d /tmp/a4.XXXXXX'      # -> $W
scp drm-harness scripts/board-scenarios.sh scripts/display-guard.sh <board>:$W/
ssh <board> -- 'sh $W/display-guard.sh detect; sh $W/display-guard.sh stop $W/display.state;
    for u in weston-graphical-session.service seatd-weston.service; do
      echo $u >> $W/display.state; systemctl stop $u; done'
for i in 01 .. 25:
  ssh <board> -- 'cd $W && sh ./board-scenarios.sh --rows A4 --trace --out $W/main/run$i ./drm-harness'
# KVM attempt (see "KVM")
scp -r <board>:$W/main RUNDIR/
ssh <board> -- 'sh $W/display-guard.sh restore $W/display.state; systemctl is-active ...'
ssh <board> -- 'rm -rf $W; ls -a /tmp; systemctl is-active weston-graphical-session seatd-weston'
# host: every kept file through scripts/redact-board-log.sh, then
sh scripts/check-no-board-secrets.sh -- docs/observed/stm32mp257-a4-repeat-2026-12-12 <this page> docs/observed/stm32mp257-kvm.md
```

Per run the harness ran `--source kernel-lease --frames 60 --buffers 3 --seconds 3
--trace FILE revoke` (the `args=` of each `revoke.log`). The fields below come from the
`before_revoke`, `revoke_result` and `VERDICT` lines of `revoke.log` and from
`revoke.trace-check`.

## Results, one row per run (observed 2026-12-12, at `355baf17`)

`first_attempt_us` is the time from the revocation to the `DeviceLost` of the first
attempt. The harness at this commit prints no `pending=` field in `revoke_result`, so
that column says "not printed"; `still_busy` is printed. Every run's
`first_attempt` was `Err(Backend(DeviceLost))`, `second_attempt`
`Err(Plan(UnknownOutput(OutputId(41))))`, `device_lost_events=1`, `outputs_after=0`,
`planes_after=0`, `lease_revoked=1`, `commit-like records after before_revoke=0`, the
runner exit status 0, the trace 365 lines with `failed=0`, `commit_err 0`, `dropped 0`
and an empty `revoke.trace-check.err`.

| Run | A4 | before_revoke | first_attempt_us | released | still_busy | pending | trace-check | Files |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01 | PASS | `frames=60 releases=118 on_screen=3,6` | 7981 | 3,6 | - | not printed | commit 60 / latched 60 / released 120 / device_lost 1 | [run01](observed/stm32mp257-a4-repeat-2026-12-12/run01/) |
| 02 | PASS | `frames=60 releases=118 on_screen=3,6` | 7866 | 3,6 | - | not printed | commit 60 / latched 60 / released 120 / device_lost 1 | [run02](observed/stm32mp257-a4-repeat-2026-12-12/run02/) |
| 03 | PASS | `frames=60 releases=118 on_screen=3,6` | 6624 | 3,6 | - | not printed | commit 60 / latched 60 / released 120 / device_lost 1 | [run03](observed/stm32mp257-a4-repeat-2026-12-12/run03/) |
| 04 | PASS | `frames=60 releases=118 on_screen=3,6` | 8242 | 3,6 | - | not printed | commit 60 / latched 60 / released 120 / device_lost 1 | [run04](observed/stm32mp257-a4-repeat-2026-12-12/run04/) |
| 05 | PASS | `frames=60 releases=118 on_screen=3,6` | 7835 | 3,6 | - | not printed | commit 60 / latched 60 / released 120 / device_lost 1 | [run05](observed/stm32mp257-a4-repeat-2026-12-12/run05/) |
| 06 | PASS | `frames=60 releases=118 on_screen=3,6` | 6414 | 3,6 | - | not printed | commit 60 / latched 60 / released 120 / device_lost 1 | [run06](observed/stm32mp257-a4-repeat-2026-12-12/run06/) |
| 07 | PASS | `frames=60 releases=118 on_screen=3,6` | 7858 | 3,6 | - | not printed | commit 60 / latched 60 / released 120 / device_lost 1 | [run07](observed/stm32mp257-a4-repeat-2026-12-12/run07/) |
| 08 | PASS | `frames=60 releases=118 on_screen=3,6` | 7921 | 3,6 | - | not printed | commit 60 / latched 60 / released 120 / device_lost 1 | [run08](observed/stm32mp257-a4-repeat-2026-12-12/run08/) |
| 09 | PASS | `frames=60 releases=118 on_screen=3,6` | 7881 | 3,6 | - | not printed | commit 60 / latched 60 / released 120 / device_lost 1 | [run09](observed/stm32mp257-a4-repeat-2026-12-12/run09/) |
| 10 | PASS | `frames=60 releases=118 on_screen=3,6` | 7903 | 3,6 | - | not printed | commit 60 / latched 60 / released 120 / device_lost 1 | [run10](observed/stm32mp257-a4-repeat-2026-12-12/run10/) |
| 11 | PASS | `frames=60 releases=118 on_screen=3,6` | 7858 | 3,6 | - | not printed | commit 60 / latched 60 / released 120 / device_lost 1 | [run11](observed/stm32mp257-a4-repeat-2026-12-12/run11/) |
| 12 | PASS | `frames=60 releases=118 on_screen=3,6` | 7886 | 3,6 | - | not printed | commit 60 / latched 60 / released 120 / device_lost 1 | [run12](observed/stm32mp257-a4-repeat-2026-12-12/run12/) |
| 13 | PASS | `frames=60 releases=118 on_screen=3,6` | 6424 | 3,6 | - | not printed | commit 60 / latched 60 / released 120 / device_lost 1 | [run13](observed/stm32mp257-a4-repeat-2026-12-12/run13/) |
| 14 | PASS | `frames=60 releases=118 on_screen=3,6` | 6351 | 3,6 | - | not printed | commit 60 / latched 60 / released 120 / device_lost 1 | [run14](observed/stm32mp257-a4-repeat-2026-12-12/run14/) |
| 15 | PASS | `frames=60 releases=118 on_screen=3,6` | 6644 | 3,6 | - | not printed | commit 60 / latched 60 / released 120 / device_lost 1 | [run15](observed/stm32mp257-a4-repeat-2026-12-12/run15/) |
| 16 | PASS | `frames=60 releases=118 on_screen=3,6` | 8129 | 3,6 | - | not printed | commit 60 / latched 60 / released 120 / device_lost 1 | [run16](observed/stm32mp257-a4-repeat-2026-12-12/run16/) |
| 17 | PASS | `frames=60 releases=118 on_screen=3,6` | 6375 | 3,6 | - | not printed | commit 60 / latched 60 / released 120 / device_lost 1 | [run17](observed/stm32mp257-a4-repeat-2026-12-12/run17/) |
| 18 | PASS | `frames=60 releases=118 on_screen=3,6` | 7858 | 3,6 | - | not printed | commit 60 / latched 60 / released 120 / device_lost 1 | [run18](observed/stm32mp257-a4-repeat-2026-12-12/run18/) |
| 19 | PASS | `frames=60 releases=118 on_screen=3,6` | 7859 | 3,6 | - | not printed | commit 60 / latched 60 / released 120 / device_lost 1 | [run19](observed/stm32mp257-a4-repeat-2026-12-12/run19/) |
| 20 | PASS | `frames=60 releases=118 on_screen=3,6` | 6369 | 3,6 | - | not printed | commit 60 / latched 60 / released 120 / device_lost 1 | [run20](observed/stm32mp257-a4-repeat-2026-12-12/run20/) |
| 21 | PASS | `frames=60 releases=118 on_screen=3,6` | 6359 | 3,6 | - | not printed | commit 60 / latched 60 / released 120 / device_lost 1 | [run21](observed/stm32mp257-a4-repeat-2026-12-12/run21/) |
| 22 | PASS | `frames=60 releases=118 on_screen=3,6` | 6507 | 3,6 | - | not printed | commit 60 / latched 60 / released 120 / device_lost 1 | [run22](observed/stm32mp257-a4-repeat-2026-12-12/run22/) |
| 23 | PASS | `frames=60 releases=118 on_screen=3,6` | 6535 | 3,6 | - | not printed | commit 60 / latched 60 / released 120 / device_lost 1 | [run23](observed/stm32mp257-a4-repeat-2026-12-12/run23/) |
| 24 | PASS | `frames=60 releases=118 on_screen=3,6` | 7899 | 3,6 | - | not printed | commit 60 / latched 60 / released 120 / device_lost 1 | [run24](observed/stm32mp257-a4-repeat-2026-12-12/run24/) |
| 25 | PASS | `frames=60 releases=118 on_screen=3,6` | 6338 | 3,6 | - | not printed | commit 60 / latched 60 / released 120 / device_lost 1 | [run25](observed/stm32mp257-a4-repeat-2026-12-12/run25/) |

Every VERDICT line, verbatim (`grep -h '^VERDICT' run*/revoke.log | sort | uniq -c`),
observed 2026-12-12:

```
     25 VERDICT revoke PASS 60 frames on planes 34,42, then revoked: DeviceLost once, buffers 3,6 released
```

Every `revoke_result` line with `first_attempt_us` taken out was the same in all 25
runs, observed 2026-12-12:

```
revoke_result first_attempt=Err(Backend(DeviceLost)) second_attempt=Err(Plan(UnknownOutput(OutputId(41)))) device_lost_events=1 released=3,6 still_busy=- outputs_after=0 planes_after=0 events=Released{buffer:BufferId(3)},Released{buffer:BufferId(6)},DeviceLost
```

## Totals and distributions

- **At `355baf17`: 25 PASS / 0 FAIL** (25 runs). — observed 2026-12-12.
- **At `eee299cb`: not run** (no FAIL at main). The 2026-12-08 record there stays
  4 FAIL / 0 PASS. — observed 2026-12-08.
- **Releases before the revocation:** `releases=118` in 25 of 25 runs, with
  `frames=60` and `on_screen=3,6` every time (2026-12-11: 118 in its one run;
  2026-12-08: 116 in the failing runs). — observed 2026-12-12; earlier values quoted.
- **Released after the revocation:** `3,6` in 25 of 25 runs (equal to `on_screen`);
  `still_busy=-` in 25 of 25. — observed 2026-12-12.
- **`first_attempt_us` (time to `DeviceLost`), n=25:** min 6338, max 8242, median
  7858, mean 7277. Sorted: 6338 6351 6359 6369 6375 6414 6424 6507 6535 6624 6644 7835
  7858 7858 7858 7859 7866 7881 7886 7899 7903 7921 7981 8129 8242. Two clusters: 11
  runs at 6338-6644 us and 14 runs at 7835-8242 us, nothing in between. All are far (observed 2026-12-12)
  inside the one-second bound of `docs/board-scenarios.md` row A4. The 2026-12-11 run
  had 6700 us; the 2026-12-08 runs printed no `first_attempt_us`. — observed
  2026-12-12. Inferred, not measured: the gap of about 1.3 ms between the clusters
  may be where the revocation fell in the frame period; it did not change the
  released set.
- **Harness wall time:** `wall_ms` 4029-4096 (one run 4096, the rest 4029-4047). —
  observed 2026-12-12.

## Verdict

**Gone at `355baf17` within 25 runs**: 0 of 25 A4 runs reproduced the 2026-12-08
FAIL, and every field that differed then (`releases` before the revoke, the
`released` set after it) was the same in all 25 runs. — observed 2026-12-12.

Inferred: at `eee299cb` the FAIL was 4 of 4 (2026-12-08, three of them A4-only runs
with the same runner options), and since then it is 0 FAIL in 26 runs (25 at `355baf17`, 1 at `73af7b2`); with the
same kernel and board image (`6.6.129`, the same ST image), the change most likely
lies in the repository between `eee299cb` and `73af7b2`, not in timing. This is not
proved: `eee299cb` was not run again today, so a change in the board's state since
2026-12-08 is not excluded. Running `eee299cb` once more in a later session would
separate the two.

## Why eee299cb was not run

The item's rule: run `eee299cb` the same number of times only if a run at main fails.
None of the 25 failed, so `eee299cb` was not built or run in this session.
— observed 2026-12-12.

## Which commit could explain the change

Source reading (host only, no board): [`docs/stm32mp257-a4-revoke-path-source.md`](stm32mp257-a4-revoke-path-source.md)
reads the `tools/drm-harness` revoke path across `eee299cb..73af7b2`. Of 280 commits, 27
touch the harness, the engine crates or the A4 runner; it tags every claim itself.

**Candidate: `70eb9fd8`** ("drain before revoke so A4's window holds only its own
events"). — read from source: the commit adds `revoke_drain::drain_then_revoke`, which
drains the session before `s.revoke()` and counts the drained `Released` events into
`releases_before`; at `eee299cb` there is no drain between the frame loop and `s.revoke()`,
and the commit message names this FAIL text. — read from source: `eec36c9f` (an ancestor of
`eee299cb`) made `Session::wait_presented` keep the events that follow the awaited
`Presented` in `Session::pending`, so a `Released` can stay queued after the frame loop
and appear in the post-revoke window. — Inferred: that this is the cause on the
STM32MP257F-DK. `70eb9fd8` is dated before `eee299cb` but is not in its history (ancestry
is the authority). Weaker candidates, all inferred: `513e1770` (trace flush per line,
timing only) and `2abbe1f0` (`--pre-revoke-ms`, only if A4 is run with a hook). The
other 24 commits are tests, scripts or other rows.

**Comparison with the board runs** (inferred, except where the run data are quoted):

- Releases before the revoke: 116 at `eee299cb` (2026-12-08) and 118 at `355baf17`
  (25 of 25) — observed. The source predicts a difference of exactly the number of
  stale `Released` events moved out of the post-revoke window by the new drain: two.
  118 − 116 = 2 matches — inferred (the counts are observed, the mechanism is not).
- Released sets: `2,5,3,6` at `eee299cb` against `3,6` at main, with `on_screen=3,6`
  in both. The two extra buffers 2 and 5 are the ones the mechanism says were already
  queued; they never appear after the revoke at main, in 25 of 25 runs — inferred.
  Consistency check, observed: trace `released` is 120 at main (118 + 2); the same
  total at `eee299cb` would be 116 + 4 = 120, so no event is lost, only moved — inferred
  (the `eee299cb` trace total is not in any record read here).
- No `--pre-revoke-ms` hook was set in these runs (method above), so `2abbe1f0` does
  not apply at main — read from source. Whether the 2026-12-11 run set one was not
  checked, so `2abbe1f0` is not excluded for that single run — inferred.
- It contradicts an earlier inference: the 2026-12-08 page took buffers 2 and 5 to be
  "the commit still in flight when the lease was revoked (engine-side pending)". The
  source points to stale queued `Released` events in the harness instead. — read from
  source (source page); which is right on the board is **not measured**.
- Not decided by the board: the 25 runs at main pass under either explanation (code
  fix or a change in timing or board state). Only runs of `eee299cb` and `70eb9fd8^`
  (predicted: fail every run) against `70eb9fd8` (predicted: pass every run) would
  separate them; none was done. The two `first_attempt_us` clusters (about 6.4 ms (observed 2026-12-12)
  and 7.9 ms) did not change the released set, so they give no support for a timing cause (observed 2026-12-12)
  at main — observed for the sets, inferred for the conclusion.

## KVM

The ninth KVM capture attempt overall failed with the same error as on 2026-12-11; no
frame, so Q1 pixel colours, Q6 transforms, NV12 colours on plane 42 and plane-34
scaling are **not run, no picture (2026-12-12)**, and `scripts/camera-check.py` was
not run. Details: [`observed/stm32mp257-kvm.md`](observed/stm32mp257-kvm.md), section
"KVM rehearsal 2026-12-12 03:44 UTC (ninth overall)". — observed 2026-12-12.

## Display state before and after

Verbatim, board-clock times
([`display-stop.txt`](observed/stm32mp257-a4-repeat-2026-12-12/display-stop.txt),
[`display-restore.txt`](observed/stm32mp257-a4-repeat-2026-12-12/display-restore.txt)),
observed 2026-12-12:

```
Tue Dec  8 23:14:00 UTC 2026
before: display-manager active
before: weston inactive
before: weston-graphical-session active
before: seatd-weston active
display-manager.service
detect exit 0
DISPLAY-GUARD stopped display-manager.service
stop exit 0
state file bytes: 24
manual stop weston-graphical-session.service exit 0
manual stop seatd-weston.service exit 0
after stop: weston-graphical-session inactive
after stop: seatd-weston inactive
display-manager.service
weston-graphical-session.service
seatd-weston.service
pgrep exit 1
```

```
Tue Dec  8 23:16:20 UTC 2026
DISPLAY-GUARD restored display-manager.service active
DISPLAY-GUARD restored weston-graphical-session.service active
DISPLAY-GUARD restored seatd-weston.service active
restore exit 0
after: display-manager active
after: weston-graphical-session active
after: seatd-weston active
harness processes: 0
compositor processes: 3
```

(`compositor processes` is `pgrep -c weston`, which counts every process whose name
contains `weston`; the 2026-12-11 page's figure of 1 came from a different count, so
the two numbers are not compared.)

`/tmp` before the run ([`board-before.txt`](observed/stm32mp257-a4-repeat-2026-12-12/board-before.txt)),
right after cleanup ([`board-after.txt`](observed/stm32mp257-a4-repeat-2026-12-12/board-after.txt))
and 10 s later ([`board-later.txt`](observed/stm32mp257-a4-repeat-2026-12-12/board-later.txt)),
observed 2026-12-12:

| Entry of `/tmp` | before (23:13:28) | after cleanup (23:16:30) | later (23:16:41) |
| --- | --- | --- | --- |
| `demo_launcher.lock` | yes | no (the ST demo launcher had not started again yet) | yes |
| `net_alias`, `netdata-ipc`, `tee-supplicant.env` | yes | yes | yes |
| six `systemd-private-*` directories (bluetooth, polkit, rng-tools, systemd-logind, systemd-resolved, systemd-timesyncd) | yes | yes | yes |
| the run's `a4.*` work directory | no (made after this listing) | no (removed) | no |

The final listing matches the one from before. `systemctl is-active
weston-graphical-session seatd-weston` printed `active` twice after cleanup, and
`systemctl is-active display-manager weston-graphical-session seatd-weston` printed
`active` three times at 23:16:41 board time (host 03:44:46 UTC). — observed 2026-12-12.

## Logs

[`observed/stm32mp257-a4-repeat-2026-12-12/`](observed/stm32mp257-a4-repeat-2026-12-12/)
holds, per run `runNN/`: `runner.txt` (the runner's stdout and exit status),
`result.txt`, `revoke.log`, `revoke.trace-check` and the empty
`revoke.trace-check.err`; `run01/revoke.trace` (365 lines); and the display and
`/tmp` files named above. The traces of runs 02-25 (365 lines each, about 36.8 KB) are
not committed; their sha256, size and line count are in
[`omitted-files.sha256.txt`](observed/stm32mp257-a4-repeat-2026-12-12/omitted-files.sha256.txt),
and their counts are in each run's `revoke.trace-check`. Rows A1-A3, A5 and A6 were
not selected (`NOT-RUN` in every `runner.txt`); their empty-result files are not kept.

Every kept file, and the 24 omitted traces, went through `scripts/redact-board-log.sh`;
none changed. Secrets check, verbatim, observed 2026-12-12:

```
$ sh scripts/check-no-board-secrets.sh -- docs/observed/stm32mp257-a4-repeat-2026-12-12 docs/stm32mp257-a4-lease-loss-repeat-2026-12-12.md docs/observed/stm32mp257-kvm.md
check-no-board-secrets: clean (files)
```

## Defects seen (described, not fixed)

- `display-guard.sh` still does not list `weston-graphical-session.service` or
  `seatd-weston.service` (as on 2026-12-11); they were added to the STATEFILE by
  hand. — observed 2026-12-12.
- The board clock is still about three days behind (no NTP). — observed 2026-12-12.
- The KVM MCP server of the lease still fails to connect (above).
