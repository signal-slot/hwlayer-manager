# In-fence board run on Raspberry Pi 4 (BCM2711, vc4) with `--fence-source vgem`, observed 2026-12-14

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

One session on the Raspberry Pi 4 (BCM2711, vc4), plan #434 item `board-rpi4`,
the same board and kernel as
[`in-fence-rpi4-2026-12-12.md`](in-fence-rpi4-2026-12-12.md), now with
`--fence-source vgem`. All results are observed 2026-12-14 (board `date -u`
21:37Z at the start) unless tagged otherwise. This is portability evidence only:
it never counts toward M1, M2 or M3.

**Short result.** BLOCKED stays. The Pi OS kernel ships no `vgem` module
(`# CONFIG_DRM_VGEM is not set`, no `vgem*` file under the module tree,
nothing in `modules.dep`), so `scripts/vgem-module-guard.sh load` exited 3
`not-shipped` and nothing could be loaded. With vgem absent the harness
printed `FENCE-SOURCE none reason=vgem-not-loaded`; F1, F2, F3a, F4 and the
implicit hold are BLOCKED `no fence source`. F3b (bad descriptors, no fence
source needed) PASSED as on 2026-12-12. No KVM or camera is attached to this
board, so the screen was not observed; every verdict comes from the log only.
The vgem fence source itself was not exercised on this board (it has no
module to load), so its round trip against a real kernel is still untested.

Evidence directory: `in-fence-rpi4-2026-12-14/`.

| File | What |
| --- | --- |
| `vgem-guard.txt` | `vgem-module-guard.sh detect`, `load`, `restore` output and exit codes |
| `run-output.txt` | the on-board session output: module facts, fence-caps, both harness runs, trace-check, restore, lsmod and dmesg comparison |
| `caps.txt` | `drm-harness fence-caps --device /dev/dri/card1` output |
| `harness.log`, `trace.log` | the `fences` run and its `--trace` file |
| `harness-implicit.log`, `trace2.log` | the `implicit-hold` run and its trace file |
| `lsmod-before.txt`, `lsmod-after.txt` | sorted `lsmod` before and after (identical) |
| `dmesg-diff.txt` | `dmesg` line counts before and after and their diff (no difference) |

## Build and board

- Commit: `26b191e2dc3ba4744f4f02fe7ee78d5a8c2be6fd` (tip of the work
  branch), built with `scripts/cross-aarch64.sh --locked -p
  composition-drm-harness --bin drm-harness` (static
  `aarch64-unknown-linux-musl`), 1941632 bytes, sha256
  `35f3620dcd418f7cf6c9bd9d07bbd1e60d8a3b327d816c8dddc23abc3a5dd36e`.
- Board: Raspberry Pi 4 Model B Rev 1.4; kernel `6.12.62+rpt-rpi-v8`.
- Card: `/dev/dri/card1` is `vc4` (display), `card0` is `v3d`; connector
  `HDMI-A-1` connected. `fence-caps` exit 0: every listed plane
  `IN_FENCE_FD yes`.
- Work directory: one `mktemp -d` under `/tmp` on the board, removed
  afterwards. The harness ran as the ordinary lease user; `sudo -n` was
  available for the guard and `dmesg`.
- No display unit was active; `getty@tty1` stayed `active`.

## Fence source

Facts from the board (`run-output.txt`): `CONFIG_DRM_VGEM` is not set and
`CONFIG_SW_SYNC` is not set in the boot config; `/sys/kernel/debug/sync` does
not exist; no file named `vgem*` exists under the running kernel's module
tree and `modules.dep` has no vgem entry. Guard output (`vgem-guard.txt`):

```
VGEM-GUARD shipped=no loaded=no
VGEM-GUARD node=none
VGEM-GUARD not-shipped
VGEM-GUARD restored same-as-before=yes
```

`load` exited 3 (not shipped); `restore` exited 0. No module was loaded, no
kernel config or other setting was changed. Neither a vgem fence nor
`DMA_BUF_IOCTL_EXPORT_SYNC_FILE` could be tried: that needs the vgem node.
This agrees with [`fence-source-rpi-2026-12-14.md`](fence-source-rpi-2026-12-14.md).

## Command

```
sh ./display-guard.sh run --drm-master <dir>/guard.state -- \
  ./drm-harness --device /dev/dri/card1 --connector HDMI-A-1 --profile generic \
  --fence-source vgem --trace <dir>/trace.log fences
```

and the same with `implicit-hold` in place of `fences`. Both exited 3 (none
failed, some BLOCKED). Hold time and repeats were not used: the fenced
scenarios did not run.

## Verdicts

Every VERDICT and SUMMARY line, verbatim from `harness.log`:

```
FENCE-SOURCE none reason=vgem-not-loaded
VERDICT fence-hold BLOCKED no fence source
VERDICT fence-signal BLOCKED no fence source
VERDICT fence-error BLOCKED no fence source
VERDICT fence-badfd PASS refused before commit, frame A stayed: negative=errno 22; closed=errno 22; not-sync-file=errno 22
VERDICT fence-timeout BLOCKED no fence source
SUMMARY passed=1 failed=0 blocked=4
```

Implicit hold, verbatim from `harness-implicit.log`:

```
FENCE-SOURCE none reason=vgem-not-loaded
VERDICT implicit-hold BLOCKED no fence source
```

Mapping: F1 `fence-hold` BLOCKED, F2 `fence-signal` BLOCKED, F3a
`fence-error` BLOCKED, F3b `fence-badfd` PASS, F4 `fence-timeout` BLOCKED,
implicit hold BLOCKED. (F3b is a bad descriptor case; the vgem source is not
a producer here and was not used.) A closed descriptor gives `EINVAL` on vc4,
as on 2026-12-12.

- **Latency and hold timing:** not measured (no fence was taken).
- **Trace:** 13 lines; `drm-harness trace-check` on the board exit 0: `hdr 1`,
  `check 3`, `validate 3`, `commit 2`, `commit_ok 2`, `latched 2`,
  `released 2`, every other count 0. The implicit-hold trace holds only its
  header line (not a producer: no frame was committed).

## §7 cause for each FAIL

No scenario FAILED, so no §7 cause applies. F1's question for vc4 (whether an
unsignalled fence holds the previous frame, see
[`vc4-source.md`](vc4-source.md)) stays open on this board.

## Screen and console

Screen not observed: no KVM or camera is attached to this board. Picture
verdicts: not observed.

Serial console: leased, but the connection timed out when read, so nothing
was read from it and no oops could be watched for there. Kernel messages were
taken over ssh instead: `dmesg` had the same line count before and after and
no difference (`dmesg-diff.txt`), so no oops, warning or other new message
appeared. ssh held throughout.

## Leaving the board as found

- `vgem-module-guard.sh restore`: `VGEM-GUARD restored same-as-before=yes`,
  exit 0. `lsmod` before and after are identical.
- display-guard printed `DISPLAY-GUARD none` before and after each run; no
  unit was stopped. Afterwards `getty@tty1` `active`, `HDMI-A-1` connected,
  no `drm-harness` process left.
- The work directory under `/tmp` was removed; no file was left outside it,
  nothing mounted, no module loaded, the board was not rebooted.

## What would make this board take a fence

Unchanged from the 2026-12-12 page: a kernel with `CONFIG_DRM_VGEM=m`
(then `--fence-source vgem` plus the guard would apply as written) or
`CONFIG_SW_SYNC=y`. Both are a kernel change, which this plan excludes.
