# Procedure: pending release-fence board sessions

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

For the agents of the eight board sessions that run the `drm-harness` external-producer release-fence scenario with `--early-release`, so that the producer waits on a release fence that has not signalled yet. The 2026-12-13 runs all reported "already signalled on receipt"; the blocking branch of the wait was not exercised (see the "What this does not show" section of `release-producer-rpi5-2026-12-13.md`). This page is procedure only. It contains no measurement; every figure on the session pages is tagged `observed <date>` or `not measured`. The sessions are portability evidence only: they claim nothing about M1, M2 or M3.

## Names

These names are in `tools/drm-harness/src` and in the output of `scripts/release-producer-summary.py` on `main`. The summary names are as printed on `scripts/release-producer-summary-fixtures/pending.txt`.

| Name | Where |
| --- | --- |
| `--early-release` | `drm-harness` option: `Released` and its release fence are sent right after the replacing commit returns, before the latch |
| `was_pending=` | field on each `release_fence_wait` log line |
| `early_releases=`, `early_release=` | fields on the `producers` line |
| `received_pending_on_receipt=` and the wait time of waits on pending fences | `scripts/release-producer-summary.py` summary line (also `waits_on_pending=`, `pending_wait_us_max=`, `pending_wait_us_median=`, `early_release=`, `early_releases=`) |

Before the session, on the host, check the tree you build from: `grep -rn "early-release" tools/drm-harness` and `grep -n "received_pending_on_receipt" scripts/release-producer-summary.py`. If either is missing, stop: without them the run only repeats the 2026-12-13 result. Say so in the report and do not use the board.

## Rules

- One session per board, one dated page per session. The eight boards are rpi5, reterminal (reTerminal CM4), stm32mp257f-dk, rpi4 (Raspberry Pi 4), nanopc-t6, ok3572-c (Forlinx OK3572-C), nanopc-t6-2 (the second NanoPC-T6) and armadillo-x2 (Atmark Armadillo X2). Not in this procedure: any other board.
- ssh only. No reboot, no boot-chain change, no display configuration change, no sudo unless the lease login is root. Nothing is mounted, loaded or installed on the board.
- The display stack is stopped and restored only by `scripts/display-guard.sh`, called through `release-producer-board-run.sh` (`stop` and `restore` only), exactly as in the 2026-12-13 runs.
- Every figure on the page is tagged `observed <YYYY-MM-DD>` (the board `date -u` day) or `not measured`.
- Portability evidence only. Write nothing about M1, M2 or M3.
- Board addresses, IPs, host names, ssh user names and credentials come from the lease and never go into files, commands kept in the page or commits. Write `<work-dir>` and `<board>` in the page text.

## 1. Build on the host

Same build as the 2026-12-13 pages, from the tip of `main` that contains the `--early-release` change:

```sh
bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
```

Target triple, as the existing pages record it: `aarch64-unknown-linux-musl`, a static binary, for every one of the eight boards (rpi5, reTerminal, NanoPC-T6, OK3572-C, the second NanoPC-T6 and Armadillo X2 in the 2026-12-13 pages; STM32MP257F-DK and rpi4 in the 2026-12-12 pages). Write down the commit, the byte size and the sha256 of the binary for the page (`git rev-parse HEAD`, `wc -c`, `sha256sum`). The 2026-12-13 binary had 1880776 bytes; the new one will differ, so state the new size only from your own build.

## 2. Deploy over ssh

As in the 2026-12-13 sessions: copy the binary and the two scripts `scripts/release-producer-board-run.sh` and `scripts/display-guard.sh` into one `mktemp -d` work directory under `/tmp` on the board, and run everything there. Use `scp` or `ssh` with the address and login the lease gives you; do not write them down.

`scp` does not keep the execute bit. In all three 2026-12-13 sessions (rpi5, reTerminal, NanoPC-T6) the first wrapper attempt failed with `Permission denied` on `display-guard.sh` because of this. So, in the work directory, before anything else:

```sh
chmod +x ./drm-harness ./display-guard.sh
```

The wrapper lists `/tmp` before and after (`board-tmp-before.txt`). After the session, remove the work directory.

## 3. Find the display card

Do not copy the card from an older page without checking: run `./drm-harness fence-caps --device /dev/dri/cardN` for the candidate cards and keep the output (`fence-caps-cardN.txt`). The display card needs `OUT_FENCE_PTR yes` on its CRTCs. As recorded in the 2026-12-12 and 2026-12-13 pages (observed on those dates, check again on the day):

| Board | Display card | Driver | Other card |
| --- | --- | --- | --- |
| rpi5 | `card1` | `vc4` | `card0` is `v3d` |
| reterminal | `card0` | `vc4` | `card1` is `v3d` |
| stm32mp257f-dk | `card0` | `stm32-display` (session line `driver=stm`) | none recorded |
| rpi4 | `card1` | `vc4` | `card0` is `v3d` |
| nanopc-t6 | `card0` | `rockchip-drm` | `card1` is `panthor` |
| ok3572-c | `card0` | `rockchip` | none; the only card. Vendor kernel without systemd: the guard prints `DISPLAY-GUARD no-systemd: units not managed` |
| nanopc-t6-2 | `card0` | `rockchip-drm` | `card1` is `panthor` |
| armadillo-x2 | `card1` | `imx-drm` | `card0` is `galcore` |

The three added rows are as recorded in `release-producer-ok3572-c-2026-12-13.md`, `release-producer-nanopc-t6-2-2026-12-13.md` and `release-producer-armadillo-x2-2026-12-13.md` (observed 2026-12-13, check again on the day).

On 2026-12-13 nanopc-t6-2 and armadillo-x2 had all connectors `disconnected` (see their 2026-12-13 pages and `../armadillo-x2-hdmi-no-sink-2026-12-13.md`). On any board, never force a mode or a connector, and report the harness's "no connected output" as it is. Before an armadillo-x2 run, read `/sys/class/drm/card1-HDMI-A-1/status` over ssh. If it is not `connected`, add a dated observation to `../armadillo-x2-hdmi-no-sink-2026-12-13.md` and do not run.

## 4. Run

The command line of the 2026-12-13 runs with `--early-release` added. The frame count and buffer count are the same (`--frames 600 --buffers 3`), so the results compare:

```sh
DISPLAY_GUARD=<work-dir>/display-guard.sh sh ./release-producer-board-run.sh ./drm-harness ./out -- \
  --producers external --early-release --device /dev/dri/cardN rotate --frames 600 --buffers 3
```

`cardN` is the card from section 3. If the built harness takes `--early-release` only in another position, follow `drm-harness --help` and record the exact line on the page. Capture happens inside the wrapper: `out/run-output.txt` holds stdout and stderr. The wrapper writes the raw files named in section 8; `DRY_RUN=1` shows its seven steps without touching anything.

Optionally, as in the 2026-12-13 sessions, `out-fence-timing --frames 120` between `display-guard.sh stop <state>` and `restore <state>`, with its summary from `scripts/out-fence-timing-summary.py`. It is not required for the pending scenario; if done, keep its files as in the 2026-12-13 raw directories.

If the wrapper fails before the harness runs (for example the guard is not executable), fix the cause as in section 2 and repeat; keep the failed attempt's lines in `board-run-wrapper-attempt1.txt` and say so on the page. Do not change the scripts. If the harness exits nonzero or a verdict is BLOCKED or FAIL, report it as it is.

After the run confirm on the board that no `drm-harness` process is left and that the display units are active again as before (guard lines `DISPLAY-GUARD restored <unit> active` or `DISPLAY-GUARD none`).

## 5. Copy the raw files and summarise

Copy `out/` to the host as `docs/fences/release-producer-pending-<board>-<YYYY-MM-DD>/` (see section 8), then on the host:

```sh
python3 -I scripts/release-producer-summary.py docs/fences/release-producer-pending-<board>-<YYYY-MM-DD>/run-output.txt \
  > docs/fences/release-producer-pending-<board>-<YYYY-MM-DD>/summary.txt
```

Its exit code is 0 PASS, 1 FAIL, 3 BLOCKED, 2 unreadable. Keep the summary even if not 0.

What to read in `summary.txt` (the first line of the list is the point of the session):

- `received_pending_on_receipt=`: fences that were not yet signalled when the producer received them. If it is 0, the producer still never waited on a pending fence: say exactly that, and do not claim the blocking branch was exercised.
- the wait time of waits on pending fences (`was_pending=yes` on `release_fence_wait` lines): `waits_on_pending=`, `pending_wait_us_max=`, `pending_wait_us_median=` in the summary. It is a wait time seen by the producer, not a signal latency of the kernel or a figure for any milestone.
- the 2026-12-13 counts, for comparison: `release_fences_passed_on`, `fences_received`, `received_signalled_on_receipt`, `waits`, `waits_signalled`, `waits_unsignalled`, `unwaited`, `double_fence`, `double_release`, `problems`.
- the `producers` line fields `early_releases=` and `early_release=` (also printed by the summary as `early_release=on` and `early_releases=<n>`), to show that the option was on.

Copy the figures from the script output; do not compute or round them by hand.

## 6. Make the page

```sh
python3 -I scripts/release-producer-page-skeleton.py \
    --board <board> --soc-label '<SoC, driver>' --date <YYYY-MM-DD> \
    --raw-dir release-producer-pending-<board>-<YYYY-MM-DD> \
    --summary docs/fences/release-producer-pending-<board>-<YYYY-MM-DD>/summary.txt \
    > docs/fences/release-producer-pending-<board>-<YYYY-MM-DD>.md
```

`<board>` is the lowercase slug (`rpi5`, `reterminal`, `stm32mp257f-dk`, `rpi4`, `nanopc-t6`, `ok3572-c`, `nanopc-t6-2`, `armadillo-x2`). Fill in the placeholders using the 2026-12-13 pages as the model (`release-producer-rpi5-2026-12-13.md`, `release-producer-reterminal-2026-12-13.md`, `release-producer-nanopc-t6-2026-12-13.md`): what was run (exact command line with `--early-release`, commit, binary size and sha256, exit codes), environment table, observed figures table, verdict, what this does not show, leaving the board as found, raw files. Rules for the text:

- every figure row and every line with a timing number carries `observed <date>` (or `not measured`);
- state the pending count first: how many of the received fences were pending on receipt, and the wait time of those waits; if none, say the producer again did not wait on a pending fence;
- the "what this does not show" section says: portability evidence only, nothing about M1, M2 or M3, one board, one run, one kernel, one frame count, no picture checked unless it was;
- no host name, address, IP, user name, serial device path or credential. The board model and kernel version from `/proc/device-tree/model` and `uname -r` are fine.

## 7. Checks before committing

From the repository root, all four must pass on the page and the raw directory:

```sh
sh scripts/check-fence-claims.sh
sh scripts/check-timing-claims.sh
sh scripts/check-no-board-secrets.sh
sh scripts/check-no-farm-ids.sh
```

If one fails, fix the page text (a missing date on a timing line, an address, a farm id such as a resource name) and run all four again. Do not edit the checks. Citing the page in `status.md`, `README.md` or `property-presence.md`, and any linter rule for the new page name, belong to a later item; do not touch those files.

## 8. Names and raw-directory layout

- Page: `docs/fences/release-producer-pending-<board>-<YYYY-MM-DD>.md`
- Raw directory: `docs/fences/release-producer-pending-<board>-<YYYY-MM-DD>/`

`<YYYY-MM-DD>` is the board `date -u` day of the session. Layout, as in the 2026-12-13 raw directories (`release-producer-rpi5-2026-12-13/`):

| File | What |
| --- | --- |
| `environment.txt` | kernel, DRM driver names, `fence-caps` exit code (wrapper) |
| `fence-caps.txt` | the wrapper's `fence-caps` (default card; may fail on a non-display card) |
| `fence-caps-cardN.txt` | `fence-caps --device /dev/dri/cardN`, exit code last line |
| `run-output.txt` | stdout and stderr of the run, producer lines included |
| `exit-status.txt` | the harness exit status |
| `board-run-wrapper.txt` | wrapper lines outside `run-output.txt` (guard lines, wrapper exit) |
| `board-run-wrapper-attempt1.txt` | only if a first attempt failed |
| `summary.txt` | `scripts/release-producer-summary.py` output (host) |
| `dmesg.txt` | new kernel messages during the run |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls /tmp` before the display stop and at the wrapper exit |
| `out-fence-timing.txt`, `out-fence-timing-summary.txt`, `display-guard-out-fence-timing.txt` | only if the optional run was made |

## 9. Commit

Commit the page and its raw directory only, with a subject like `docs/fences: pending release-fence producer run on <board>, observed <YYYY-MM-DD>`. The commit message holds no address, host name or credential. End the report with the pending count and the verdict as printed, and with anything not measured.
