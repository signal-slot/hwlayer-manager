# Board runbook: `pvr-sw` and `galcore` fence-source sessions

Plan #481, item `vendor-fence-runbook`, 2026-12-22. **This is a procedure.** It holds no measurement
and no board result, and it makes no milestone claim: nothing here counts toward M1, M2 or M3. It is
written for the board items of plan #481 (the AM62P `pvr-sw` preflight and F1–F4 run, then the
Armadillo-X2 and STM32MP257F-DK `galcore` preflights and F1–F4 runs).

The facts come from [`vendor-gpu-fence-sources-design.md`](vendor-gpu-fence-sources-design.md)
(§3.6, §4.6–§4.7, §5.5–§5.6, §8, §9) and from the procedure of two earlier board pages:
[`kbase-kcpu-fences-ok3572-c-2026-12-21.md`](kbase-kcpu-fences-ok3572-c-2026-12-21.md) and
[`in-fence-verdin-am62p-2026-12-13.md`](in-fence-verdin-am62p-2026-12-13.md).

Statement tags used below:

- `read from source`: taken from the design note, a script README or the repository, not run here.
- `inferred`: a conclusion from tagged statements, not run here.
- `not measured`: no value exists yet. A board run supplies it, with its date.

The plan's features (`--fence-source pvr-sw|galcore`, `fence-source-check`, `galcore-release`,
`--frame-layers`, `scripts/galcore-orphan-ids.sh`) are merged (`read from source`,
`tools/drm-harness/src/main.rs`, `scripts/`). Check on the tip you build (`--help`, `ls`) that they
exist. If one is missing, stop that step and say so in the report. Do not write a substitute.

A result you record is tagged `observed <YYYY-MM-DD>` with the board's `date -u`. A statement
without that tag and date is not an observation.

## 0. What the session tests, and what it must not claim

- `pvr-sw` is a CPU-advanced software timeline inside `pvrsrvkm`. `galcore` is a user signal wrapped
  as a native fence. Neither is a GPU job fence (`read from source`, design §0). Both are
  **not a producer**: the harness signals the fence itself.
- A PASS on F1, F2 or F4 is a software-timeline result about the display driver's in-fence
  handling. It says nothing about GPU completion, and it never counts toward M1, M2 or M3.
- Expected (`inferred`, design §8 step 6): F3a stays BLOCKED `no fence source that can signal an
  error` (neither source has an error path), F3b is unchanged, F1/F2/F4 run. A different F3a result
  is a surprise to report, not to hide.
- Whether `tidss`, `imx-drm` (LCDIF) and `stm32-display` (LTDC) honour an `IN_FENCE_FD` from these
  sources is `not measured` (design §9). A FAIL there is a display-driver result unless the
  source's own self-test also failed.

## 1. Prohibitions (every board)

- **No GPU jobs.** No GL/Vulkan client, no job submission, no firmware load. The sources need none
  (`read from source`).
- **Never read galcore's debugfs `dump_trigger`, `mmu` or `load`** (also not with `cat` for a
  look). `dump_trigger`'s read handler powers the GPU and dumps state (`read from source`, X2
  survey §2.5). No preflight, `source-facts` or `ls -R` step may read them. Listing the directory
  names is the most a session does.
- **Never signal, set or destroy a galcore signal id the harness did not create** in this session
  (weston and other clients use user signals in the same global table) (`inferred`, design §5.5).
  `galcore-release` gets only ids taken from this session's `galcore_fence` records.
- **No addresses or credentials in any file**: no IP, MAC, host name, ssh destination, key,
  password or token in the evidence files, the page, the commit message or the report. The ssh
  destination comes from the lease and stays in the environment. Replace the work directory name
  with `<dir>` as the kbase page did. Run `scripts/am62p-torizon-check.sh` (it scrubs addresses)
  and still `grep` your evidence for `[0-9]\+\.[0-9]\+\.[0-9]\+\.[0-9]\+` and for the lease
  destination before committing.
- **No boot-chain change on the AM62P** (see §6). No U-Boot environment, ostree, kernel,
  device-tree, firmware, remoteproc or driver bind/unbind change, no package install, no reboot.
- **No write to a kbase/galcore/pvr tunable**, no module load, no mount. Read-only facts only.
- **No claim of a milestone**, and no board result without its date on the same line
  (`scripts/check-fence-claims.sh` fails an undated one).

## 2. Build

On the host, from the tip that holds the items you need. Check first that the items exist
(`git log --oneline | head`, and `grep -c pvr-sw tools/drm-harness/src/main.rs`; for galcore
`grep -c galcore tools/drm-harness/src/main.rs`).

```
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
```

- The script prints `toolchain: <route>` and the executable path on stdout. Record both, and the
  commit (`git rev-parse HEAD`), the size and the `sha256sum` (the 2026-12-21 kbase run built the
  same way: static `aarch64-unknown-linux-musl`, linked by `rust-lld`).
- It ends with `file` on the output. It must say `ARM aarch64`. If it does not, stop.
- Run the host checks that guard the code before copying (`cargo test -p composition-fd`,
  `cargo test -p composition-drm-harness`). The board needs no `cargo`.
- Copy `drm-harness` and `scripts/display-guard.sh` to the board with `scp` into one `mktemp -d`
  work directory under `/tmp`. Copy the script and the binary again for each board session; do not
  reuse an old binary. After the copy, `chmod +x` both (a copy can drop the execute bit), and check
  that the sha256 on the board equals the host's.
- The AM62P and the STM32 board are aarch64 as well; the same binary serves all three
  (`inferred`: all three run an aarch64 kernel). Check with `uname -m` on each.

## 3. Evidence files

Put them in `docs/fences/<page-name>/` next to the page, as the 2026-12-21 kbase run did. The page
name follows the existing scheme (for example `pvr-sw-fences-verdin-am62p-<date>.md`). The page
itself is checked with `scripts/check-fence-board-page.sh` (it needs `not a producer` for these
sources) and `scripts/check-fence-claims.sh`.

| File | What |
| --- | --- |
| `source-facts.txt` | read-only facts: node modes (`renderD*` for `pvr-sw`, `/dev/galcore` for `galcore`), `/sys/class/drm/*/device/driver` names, `/proc/config.gz` symbols (`CONFIG_SYNC_FILE`, `CONFIG_SW_SYNC`), `uname -r`, `lsmod` names. No galcore debugfs content (§1) |
| `fence-caps.txt` | `drm-harness fence-caps --device <card>` output and exit code |
| `preflight.txt` | the preflight output of §4: the `FENCE-SOURCE` and info lines, the self-test `release_ms`, exit code, with its `date -u` |
| `run-output-fences.txt`, `harness-fences.log`, `trace-fences.log`, `dmesg-fences.txt` | run of `fences` (F1–F4): ssh output, harness log with display-guard lines, `--trace` file, new kernel log lines |
| `trace-check.txt` | `drm-harness trace-check` on the board, one block per trace |
| `check-fence-order.txt` | `scripts/check-fence-order.sh harness-fences.log trace-fences.log` (host) and exit code |
| `torizon-check-before.txt`, `torizon-check-after.txt` | AM62P only: `scripts/am62p-torizon-check.sh`, `rc=` last (§6) |
| `container-before.txt`, `container-stop.txt`, `container-after.txt` | AM62P only: the demo container's state and the `docker stop` / `docker start` results |
| `galcore-fence-records.txt`, `orphan-release.txt` | galcore only: the `galcore_fence point= signal_id=` records of the preflight, and the kill -9 recovery test of §7 |
| `board-tmp-before.txt`, `board-tmp-after.txt`, `end-state.txt` | `/tmp` listing before and after, and the end-state check |
| `kvm-*.jpg` | optional stills (AM62P: tailvision-am62p if leased; STM32: serial-am62p or the display camera if leased) |

Before the first run take the kernel log length (`dmesg | wc -l`), and take the new lines after each
run (`dmesg | tail -n +<before+1>`). On the AM62P read `dmesg` as the lease user if allowed; if it
needs root, use sudo for `dmesg` only.

## 4. Preflight

Aim: open the node, print the source lines, run the source's self-test, record a dated
`release_ms`. **No display commit.** Do the preflight with the display stack as found (no
display-guard), so a failed open cannot leave the display stopped.

The preflight is `drm-harness fence-source-check` (`read from source`: `tools/drm-harness/src/fences.rs`
`parse_check`, `run_check`; usage text in `main.rs`). It opens the source the way the fence scenarios
do, so the source's self-test runs at open. It opens no DRM card, takes no DRM master and commits
nothing, so it needs no display-guard.

```
drm-harness fence-source-check --fence-source <pvr-sw|galcore> [--hold <N>] [--hold-ms <MS>]
```

- `--fence-source` is required and takes only `pvr-sw` or `galcore` (`read from source`).
- `--hold <N>` (1 to 64, `CHECK_MAX_HOLD`) then makes N fences, holds them and releases them.
  `--hold-ms <MS>` (only with `--hold`) sets how long; without it the hold lasts until SIGTERM or
  SIGINT. Plain preflights use neither (`held=0`); `--hold` is for the kill -9 test of §7.3.
- Exit 0 if the source opened (and every held fence was made and released), 1 if not (the reason is
  on the `FENCE-SOURCE` line), 2 on a usage error (`read from source`).

Lines printed, in order (`read from source`; `<..>` values come from the board). A `harness
version=... scenario=fence-source-check args="..."` line comes first.

`pvr-sw`:

```
FENCE-SOURCE pvr-sw reason=opened
PVR-SW-SOURCE first_point=<n> release_ms=<self-test>
fence_source_check source=pvr-sw held=0 result=opened
```

`galcore`:

```
FENCE-SOURCE galcore reason=opened
GALCORE-SOURCE abi=<nxp-6.4.11|st-6.4.21> version=<maj.min.patch> build=<n> hw_type=<n> release_ms=<self-test>
fence_source_check source=galcore held=0 result=opened
```

With `--hold <N>`, these lines follow the info line (`galcore` only for the first):

```
galcore_fence point=<p> signal_id=<id>          (galcore: one per created fence)
fence_hold held=<N> hold_ms=<MS|until-stopped> pid=<PID>
fence_cleanup signalled_to=<p> result=ok
fence_source_check source=<S> held=<N> result=released
```

The last line's `result` is one of `opened`, `released`, `not-opened`, `create-failed`,
`release-failed`. If creating a fence fails a `fence_hold point=<p> result=create-failed error=...`
line is printed instead of the `fence_hold held=` line.

No `fence_source ... hold_limit_ms=` line is printed for `pvr-sw` or `galcore`: that record is
printed only for a source that has a hold limit, and both vendor sources have none
(`read from source`, `source_record_line` in `fences.rs`; `hold_limit_ms()` is `None` in the
`pvr_sw`/`galcore` source tests).

Real output, as examples only: `pvr-sw` on the Verdin AM62P,
[`in-fence-verdin-am62p-2026-12-22.md`](in-fence-verdin-am62p-2026-12-22.md) (`observed 2026-12-22`,
`release_ms` 0.035, 0.031, ...); `galcore` on the Armadillo-X2
[`in-fence-armadillo-x2-2026-12-22.md`](in-fence-armadillo-x2-2026-12-22.md) (`observed 2026-12-22`,
`abi=nxp-6.4.11`) and on the STM32MP257F-DK
[`in-fence-stm32mp257f-dk-2026-12-22.md`](in-fence-stm32mp257f-dk-2026-12-22.md) (`observed
2026-12-22`, `abi=st-6.4.21`). Each of those pages carries the three runs of step 4.
State in the evidence that `fence-source-check` was the form used.

Steps:

1. Boards: take `date -u` and record the board facts of `source-facts.txt`.
2. Run the preflight. Record the exit code.
3. Read the reason. A reason other than `opened` is a result, not an error to retry away. The
   reasons are `read from source` (design §8): `pvr-sw-not-present`, `pvr-sw-lookup-failed-<kind>`,
   `pvr-sw-permission-denied`, `pvr-sw-open-failed-<kind>`, `pvr-sw-no-native-sync`,
   `pvr-sw-setup-failed-<step>`, `pvr-sw-self-test-failed-<hold|release|status>`; and
   `galcore-not-present`, `galcore-permission-denied`, `galcore-open-failed-<kind>`,
   `galcore-abi-unknown`, `galcore-no-native-fence`, `galcore-setup-failed-<step>`,
   `galcore-self-test-failed-<hold|release|status>`. Record it and the `date -u`. Do not change the
   board to make it open.
4. On `opened`, record `release_ms` with its date as `observed <date>`. Run the preflight three
   times (as kbase did with its three sessions) so the page carries three `release_ms` values.
5. Run `dmesg` diff: no `pvrsrvkm`/`galcore` warning is expected (`inferred`); any new line is
   quoted verbatim.
6. If the ABI of a galcore board is `galcore-abi-unknown`, stop: send nothing else, record the
   reply, and report. The probe order is the source's (`read from source`, design §5.3: NXP form
   first, then ST form); never send a hand-made ioctl.

## 5. F1–F4 under display-guard

Run each scenario group in one display-guard session with its own absolute state file under `/tmp`
(`display-guard.sh` refuses any other place). Hold lengths follow the 2026-12-12 pages and the
kbase run: `--hold-ms 5000`. `fence-timeout` (F4) uses latch timeouts of hold/2 and hold*2
(`read from source`, `tools/drm-harness/README.md`).

```
sh ./display-guard.sh run --drm-master <dir>/guard-fences.state -- \
  ./drm-harness --device <card> --connector <connector> --profile generic \
  --fence-source <pvr-sw|galcore> --hold-ms 5000 --trace <dir>/trace-fences.log fences
```

- `<card>` and `<connector>` come from the board's own `fence-caps`/session lines of the same day,
  not from this page (AM62P: `tidss` card, the single connected connector; X2: the `imx-drm` card;
  STM32: the `stm32-display` card). Check `master=yes` and the driver name in the harness
  `session` line.
- Exit code of the `fences` group (`read from source`, `exit_status` at
  `tools/drm-harness/src/main.rs:944-952`, called for the group at `main.rs:1198`): 1 if any
  scenario FAILed, else 3 if any was BLOCKED, else 0; a usage or trace-file error ends with 2
  (`main.rs:1147`, `1162`, `1176`). With F3a BLOCKED and no FAIL the code is 3 (`inferred`, as kbase's
  run 1). **Exception, `observed 2026-12-23`:** on the Armadillo-X2 (one plane per CRTC) a
  `--frame-layers 1` run exits 1, because F3b (`fence-badfd`) keeps two layers
  (`fences.rs:180`, `190`, `ONE_LAYER_SCENARIOS`) and FAILs in planning with `NoPlane { layer: 1 }`
  ([`in-fence-armadillo-x2-2026-12-23.md`](in-fence-armadillo-x2-2026-12-23.md)); F1/F2/F4 are
  judged from their own VERDICT lines, not from the exit code. Any other code is recorded as is.
- Run `drm-harness trace-check <trace>` on the board and `scripts/check-fence-order.sh` on the host.
- For the F2 latency, quote the F2 `VERDICT` line verbatim: `n`, `median_ms`, `max_ms`,
  `violations`. A pvr-sw INC is synchronous, so its F2 compares with `sw_sync` boards (`inferred`).
- Hold lengths are not capped for either source: no `fence_source ... hold_limit_ms=` line is
  printed and `hold_limit_ms()` is `None` (`read from source`, §4).
- After each run: read the `DISPLAY-GUARD` lines. `restored ... active` must follow the stop, but it
  means only that systemd reports the unit active, not that the display works: on the
  STM32MP257F-DK the guard printed it with exit 0 while weston was blocked in D state and the screen
  still showed the held frame (`observed 2026-12-24`,
  [`kill-recovery-stm32mp257f-dk-2026-12-24.md`](kill-recovery-stm32mp257f-dk-2026-12-24.md)).
  After a kill or a stuck commit, release first and restart the compositor second (§7.3), then
  confirm the display by hand.
  `DISPLAY-GUARD none` or `no-systemd: units not managed` mean the guard stopped nothing (as on
  the AM62P 2026-12-13 page); the display is then confirmed another way (see each board).
- Optional `fence-hold` run with `--hold-after-signal-ms 8000` for KVM/camera stills, as on the
  kbase page; use `scripts/fence-step-snap.sh` if a picture device is leased.

Record every VERDICT and SUMMARY line verbatim, tagged `observed <date>`, and label F1/F2/F4 as
**software-timeline results, not GPU completion**. State that the fence is not a producer.

## 5a. F5 `readiness-latch` on the vendor sources

F5 (`drm-harness readiness-latch`, [`readiness-latch-design.md`](readiness-latch-design.md)) runs
three cases on one session: `below-latch` (R < L < hold), `above-latch` (L < R < hold) and
`above-hold` (R > hold). It is not part of the `fences` group and has its own run. Command shape as
on [`readiness-latch-nanopc-t6-2026-12-23.md`](readiness-latch-nanopc-t6-2026-12-23.md):

```
sh ./display-guard.sh run --drm-master <dir>/guard-readiness-latch.state -- \
  ./drm-harness --device <card> --connector <connector> --profile generic \
  --fence-source <pvr-sw|galcore> --hold-ms 3000 --latch-timeout-ms 1500 \
  [--frame-layers 1] --trace <dir>/readiness-latch-trace.log readiness-latch
```

- `--fence-source pvr-sw` (Verdin AM62P) and `--fence-source galcore` (STM32MP257F-DK, Armadillo-X2)
  are accepted by `readiness-latch` (same `Requested::parse` and `fences::open_source` as §5;
  `host-tested`).
- `--hold-ms` is H and `--latch-timeout-ms` is L (default H/2); `--readiness-timeout-ms` takes the
  three R values (default: the design's margins from H and L). Keep the design's ordering and
  margins; the harness refuses a break with exit 2 or reports BLOCKED.
- `pvr-sw` and `galcore` have no hold limit (`hold_limit_ms()` is `None`, no `hold_limit_ms=` field
  in `readiness_latch_params`), so any hold stays within the source's limit.
- `--frame-layers 1|2` (default 2): for `imx-drm`, one plane per CRTC (Armadillo-X2), use
  `--frame-layers 1`: frames A and B are one full-screen buffer on the primary plane, B's buffer
  carries the `IN_FENCE_FD`, and each case prints `fence_frame_layers scenario=readiness-latch-<case>
  layers=1`. A frame A not planned on the primary plane alone gives BLOCKED. Without the option the
  frames have two layers, as in the runs of 2026-12-23.
- Record the three VERDICT lines verbatim, tagged `observed <date>`, as portability evidence only
  (never M1 to M3), and pass the evidence through `scripts/redact-board-log.sh`.

## 6. Board AM62P (Verdin AM62P, `pvr-sw`, `tidss`)

Lease: `target:am62p`, ssh only. The ssh destination is `AM62P_SSH_DEST` from the lease and is never
written to a file.

**Rule (project):** the session stays on the running Torizon, never changes the boot chain, and
ends with `scripts/am62p-torizon-check.sh` and a dated `TORIZON UP` over ssh.

1. **Before.** Read `/proc/sys/kernel/random/boot_id` over ssh. Run
   `AM62P_SSH_DEST=<from the lease> sh scripts/am62p-torizon-check.sh` and save the output with
   `rc=` last in `torizon-check-before.txt`. It must end in `TORIZON UP`. If it does not, stop:
   the board is not on Torizon and this item must not boot or flash anything; report it.
   Optionally take a `scripts/am62p-state-snapshot.sh` snapshot for the later `compare`.
2. **Facts.** `card0` is `tidss` and `card1` (the GPU) is `pvrsrvkm` on the 2026-12-13 page; the
   render node `renderD128` is `crw-rw-rw-` (`observed 2026-12-21`, design §3.1). Check again today
   and record. The lease user (groups `video`, `docker`) needs no root for `pvr-sw` (`read from
   source`, design §3.4); sudo is allowed only to read which processes hold `card0`.
3. **Preflight** (§4) with the demo container running. The demo container's GL client uses
   `pvrsrvkm` through its own files; whether opening the node disturbs it is `not measured`. Record
   `docker ps` before and after the preflight, and look for new `pvrsrvkm` lines in `dmesg`.
   Whether `SRVKM_INIT{2}` works while the container holds the GPU is `not measured` (design §9):
   a refusal is `pvr-sw-no-native-sync` or `pvr-sw-setup-failed-<step>`; record it.
4. **F1–F4 run.** `tidss` needs DRM master, which the demo container (`slint-fx-demo`) holds, and
   the display guard stops no display unit there (`DISPLAY-GUARD none` on 2026-12-13). So stop the
   container for the run, as the 2026-12-13 page did, and start it again even on failure (an
   `EXIT` trap in the session script):
   - before: `docker ps` into `container-before.txt`, and which processes hold `card0`;
   - `docker stop slint-fx-demo` (exit code in `container-stop.txt`);
   - the §5 command inside display-guard, with the `tidss` card and the connected connector;
   - `docker start slint-fx-demo` from the trap, then `docker ps` 5 s later into
     `container-after.txt`: it must show `Up` and a process holding `card0` again.
   Do not change the container's configuration, and touch no other container (`tailscale` is
   not touched). The container name is `read from source` (2026-12-13 page); check `docker ps` first.
5. **Pictures (optional).** tailvision-am62p, if leased, for stills of frame A then frame B;
   serial-am62p is optional. Neither is needed for the verdicts. A serial line must not be
   used to change the boot flow (no U-Boot command, no reset).
6. **End state.** Check the display-guard lines and `docker ps` (container `Up`). Run
   `AM62P_SSH_DEST=<from the lease> sh scripts/am62p-torizon-check.sh` in its plain form and save it as
   `torizon-check-after.txt` with `rc=` last. Its final line must be `TORIZON UP`, and the file
   carries the board's `DATE`. Compare the two `BOOT_ID` lines by eye: they must be equal (no
   reboot, as on 2026-12-13). Do not pass `--boot-id-before` here: that option proves a reboot
   happened and prints `TORIZON NOT-UP` when the id is equal, which is the expected case in
   this session. Record both `PROC_UPTIME` values. Finish with the work directory removed and
   `ls /tmp` equal to `board-tmp-before.txt`. Report the dated `TORIZON UP` line verbatim. Without it
   the item is not finished.
7. The page text tags F1/F2/F4 as software-timeline results, F3a BLOCKED, and says it is not a
   producer and not a milestone.

If any step leaves the board off Torizon (a failure of the check, a hung display, a missing
container), do not improvise a boot change. Record the state, try only `docker start`/the guard
restore, and report. Recovery of the boot chain is a person's decision.

## 7. Boards with `galcore`

Common to both galcore boards (`read from source`, design §4 and §5):

- One fence needs one fresh signal; the source creates the fence **before** it sets the signal. It
  prints one `galcore_fence point=<p> signal_id=<id>` record per create (`read from source`, `fences.rs`/`main.rs` usage text).
- Release is synchronous. A hold has no time limit. F3a is BLOCKED.
- **Orphan hazard.** A harness killed between create and release leaves a fence that never signals:
  closing `/dev/galcore` only drops a reference. On a display run, a stuck in-fence can hang the
  CRTC's commit path until the fence signals or the board reboots (`inferred` for 6.12; no value exists
  yet). `FenceGuard` covers SIGTERM, SIGINT, errors and drops, but not SIGKILL, an abort or
  an OOM kill. So **never run F1–F4 on a galcore board before the kill -9 test of §7.3 has
  passed or failed and been recorded**, and **never send SIGKILL to a harness during a display
  run** (stop a stuck run with SIGTERM or SIGINT first).

### 7.1 Board Armadillo-X2 (`galcore` NXP 6.4.11, `imx-drm`)

Lease: the X2 and root. ssh destination from the lease, not in files.

- **Root.** `/dev/galcore` is `0600 root` (`observed 2026-12-21`, design §4.5). Run the harness as
  root. As a non-root user the reason is `galcore-permission-denied`; that is a result, so record
  it, then switch to root.
- ABI expected `nxp-6.4.11`: header 64-byte buffer, union at offset 40, `VERSION` reply
  `6, 4, 11, 1190909` (`read from source`, design §4.2–§4.3). A different reply is
  `galcore-abi-unknown`: stop (§4 step 6).
- Display: the `imx-drm` card (LCDIF). Use `display-guard.sh run --drm-master`; the compositor on
  this image is whatever `display-guard.sh detect` prints today (record it). The guard restores it
  after the run. If it prints `no-systemd: units not managed` or `none`, check by hand that the
  compositor process is running before and after.
- The X2 had no other galcore client when surveyed (`observed 2026-12-21`); check with
  `fuser`/`/proc/*/fd` for `/dev/galcore` holders before and after, and record them. Closing the
  last client powers the GPU off (`read from source`, design §4.7); that leaves it as found.
- Board end state: compositor active, no `drm-harness` process, `/tmp` equal to the start,
  no `galcore` holder from the session, no new `galcore` lines in `dmesg` beyond the quoted ones.

### 7.2 Board STM32MP257F-DK (`galcore` ST 6.4.21, `stm32-display`)

Lease: the board with ssh; serial-am62p is not for this board (do not assume a console).

- **weston is a galcore client.** It uses user signals in the same driver-global table. The harness
  touches **only the ids it created**. The preflight is run **with weston up** (design §8 step 4); a
  display-guard run stops weston, after which the harness may be the only client (`inferred`).
  Never run `galcore-release` for an id that is not in this session's `galcore_fence` records.
- **No root needed**: the node is `0666` (`observed 2026-12-21`, design §5.5). Run as the lease
  user first. If `galcore-permission-denied` appears, record it before using root.
- ABI expected `st-6.4.21`: **exact** 376-byte buffer, union at offset 32, `VERSION` reply
  `6, 4, 21, 1058597` (`read from source`, design §5.3). The probe order is NXP form (64 bytes)
  first, refused by the ST build before dispatch, then the ST form. This refusal without side
  effect is `inferred` and `not measured` (design §9): watch the first preflight's `dmesg` for it.
- `hardwareType` that answers is `not measured`: the source tries 3D (2) then 3D2D (1) and records
  the one that worked in the info line (`hw_type=`).
- Display: the `stm32-display` card (LTDC). Run F1–F4 under display-guard, which stops weston and
  restores it. After a normal run check the guard's `restored ... active` line, but it means only
  that the unit is active, not that the display is back. After a kill or a stuck commit do not
  restart weston first: release the orphaned fence (§7.3), check that no task is in D state with a
  DRM stack, then restart the compositor (a display-guard stop/restore cycle), and confirm the display
  by hand: the process state and a KVM still or debugfs state. On 2026-12-24 the first restore printed
  `restored ... active` while weston was blocked, and after the release the restored weston was not DRM
  master and stayed dark until a second stop/restore cycle (`observed 2026-12-24`,
  [`kill-recovery-stm32mp257f-dk-2026-12-24.md`](kill-recovery-stm32mp257f-dk-2026-12-24.md), steps
  6, 9 and 10).
- Board end state as in §7.1, plus weston active.

### 7.3 kill -9 recovery test (galcore, preflight, before any display run)

Aim: measure whether a second process can release an orphaned fence by its signal id (design §4.6,
§8 step 5). Everything in this subsection is `inferred` and `not measured` until a board run
says otherwise. The entry points are merged (`read from source`): `drm-harness galcore-release
--signal-id <id>...` (`main.rs`) and `scripts/galcore-orphan-ids.sh`. Check that both exist; if either is missing, do not run the test and do
not run F1–F4 either, say so in the report.

1. **Start a holder.** Run a harness invocation that creates a fence and then waits (a
   `fence-hold` with a long `--hold-ms`, for example `--hold-ms 60000`, in the background of the
   board shell), writing its log to `<dir>/holder.log`. It prints `galcore_fence point=1
   signal_id=<id>`. No display run is involved here: use the form the `preflight-mode-check` item
   names. Do not do this under a display commit: the orphan would hang the CRTC.
2. **Collect the ids from the log**, with the harness's own records, not by guessing:
   `sh scripts/galcore-orphan-ids.sh <dir>/holder.log` prints the
   `drm-harness galcore-release --signal-id <id>...` command. Without the script, read the
   `galcore_fence` records from `holder.log` by hand. Record the log lines in
   `galcore-fence-records.txt`.
3. **kill -9 the holder** (`kill -9 <pid>` of that background process, only that pid).
   Check with `/proc/<pid>` that it is gone.
4. **Check the orphan.** Take the fence's `sync_file` status if you still hold the fd another way;
   after the kill the holder's fd is closed, so the status cannot be read by the harness. The
   release result is therefore read from the **release process's own output** (the `galcore-release`
   command prints what it set; quote it verbatim) and, if the source offers a test mode that keeps
   the `sync_file` fd open across the kill, from the status 1. The harness offers no such mode
   (`read from source`: `fence-source-check --hold` and `galcore-release` print records only), so
   the release process's output is the evidence.
5. **Release by id.** Run the printed command (root on the X2):
   `./drm-harness galcore-release --signal-id <id> [--signal-id <id> ...]`, with only the ids of the
   holder just killed. Record its output, exit code and `date -u`.
6. **If the release fails** (non-zero exit, an error status from the driver, the status stays 0): the
   recovery by id does not work on this board (not measured on this board; a failure is a possibility to plan for, not an observation). **Reboot the board** as the
   fallback, using the board's normal reboot path from the lease (ssh `reboot`), wait for ssh, and
   record the new `boot_id`. The galcore board items then must plan a reboot after any killed
   run, and **F1–F4 must not run SIGKILL-prone** (no `kill -9` anywhere). A reboot of a galcore
   board is not forbidden by the AM62P rule (it applies only to the AM62P and its boot chain).
   After a failed or killed display run, release first and restart the compositor afterwards: a
   `display-guard` restore before the release can print `restored ... active` while the compositor is
   still blocked (`observed 2026-12-24`, STM32 page above).
7. **If it succeeds**, record the id, the exit code and `date -u` and that the board needed no
   reboot. Do not generalise: it says nothing about other ids or other boards.
8. After the test: no galcore holder from the session remains (`/proc/*/fd`), the work files are
   removed, and the display stack is as found.

## 8. End state (every board)

Before the task ends, read and record in `end-state.txt` (each line tagged with the run's own date, in the form `observed 2026-12-24`):

- no `drm-harness` process of the session and no holder of the fence node from the session;
- the display stack as found: AM62P, `slint-fx-demo` `Up` and holding `card0`; X2 and STM32, the
  compositor working: `restored ... active` is unit state only (`observed 2026-12-24`, STM32 page above), so
  after any kill or stuck commit the order is release (§7.3), check for D-state DRM tasks, restart the
  compositor, then confirm by hand (process state, KVM still or debugfs state);
- the work directory removed and `ls /tmp` equal to `board-tmp-before.txt`;
- AM62P only: the final `TORIZON UP` line of `scripts/am62p-torizon-check.sh` with its date, and
  equal `BOOT_ID` before and after;
- no board address, host name or credential in any evidence file (grep, §1).

Then check the page and the evidence on the host:

```
sh scripts/check-fence-claims.sh docs/fences/<page>.md
sh scripts/check-fence-board-page.sh docs/fences/<page>.md
```

Both must pass. The page says it is a software-timeline / user-signal fence result, that the fence
is not a producer, that F3a is BLOCKED if it is, and that it counts toward none of M1–M3. Index and
status updates are the docs-fold item's work; do not edit `docs/fences/README.md` from a board item.

## 9. What this runbook does not do

- It holds no measurement: every `release_ms`, verdict and reason in it is a placeholder for a
  board run (`not measured`).
- It makes no M1–M3 claim and no GPU claim.
- The commands and lines this page names (`--fence-source pvr-sw`, `--fence-source galcore`,
  `fence-source-check`, `drm-harness galcore-release`, `scripts/galcore-orphan-ids.sh`, the
  `PVR-SW-SOURCE` and `GALCORE-SOURCE` lines, the `galcore_fence` records) are merged
  (`read from source`); the binary's `--help` and output win over this page if they differ.
