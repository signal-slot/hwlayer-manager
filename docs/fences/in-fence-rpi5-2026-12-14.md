# In-fence board run on Raspberry Pi 5 (BCM2712, vc4) with `--fence-source vgem`, screen through the KVM, observed 2026-12-14

One session on the Raspberry Pi 5 (BCM2712, vc4), plan #434 item `board-rpi5`,
the same board and kernel as
[`in-fence-rpi5-2026-12-12.md`](in-fence-rpi5-2026-12-12.md) and
[`implicit-sync-rpi5-2026-12-12.md`](implicit-sync-rpi5-2026-12-12.md), now
with `--fence-source vgem` and with the board's KVM and serial console
watched. All results are observed 2026-12-14 (board `date -u` 22:53Z at the
start and at the end) unless tagged otherwise. This is
portability evidence only: it never counts toward M1, M2 or M3.

**Short result.** BLOCKED stays. The Pi OS kernel ships no `vgem` module
(`# CONFIG_DRM_VGEM is not set`, no `vgem*` file under the module tree,
nothing in `modules.dep`), so `scripts/vgem-module-guard.sh load` exited 3
`not-shipped` and nothing could be loaded. With vgem absent the harness
printed `FENCE-SOURCE none reason=vgem-not-loaded`; F1, F2, F3a, F4 and the
implicit hold are BLOCKED `no fence source`. F3b (bad descriptors, no fence
source needed) PASSED as on 2026-12-12. No fence was held, so the screen
could not show frame A during a hold or frame B after a signal: both screen
verdicts are not measured. The three KVM stills show the tty1 console before
and after the runs. The vgem source's round trip against a real kernel is
still untested on this board, as on the Raspberry Pi 4
([`in-fence-rpi4-2026-12-14.md`](in-fence-rpi4-2026-12-14.md)).

Evidence directory: [`in-fence-rpi5-2026-12-14/`](in-fence-rpi5-2026-12-14/).

| File | What |
| --- | --- |
| [`build.txt`](in-fence-rpi5-2026-12-14/build.txt) | commit, build command, size and sha256 of the binary |
| [`source-facts.txt`](in-fence-rpi5-2026-12-14/source-facts.txt) | model, kernel, config lines, DRM module tree, vgem lookups, cards, connectors |
| [`vgem-guard.txt`](in-fence-rpi5-2026-12-14/vgem-guard.txt) | `vgem-module-guard.sh detect`, `load`, `restore` output and exit codes |
| [`run-output.txt`](in-fence-rpi5-2026-12-14/run-output.txt) | the on-board session output: facts, guards, fence-caps, both harness runs (summary lines), trace-check, restore, comparisons |
| [`caps.txt`](in-fence-rpi5-2026-12-14/caps.txt) | `drm-harness fence-caps --device /dev/dri/card1` output |
| [`harness.log`](in-fence-rpi5-2026-12-14/harness.log), [`trace.log`](in-fence-rpi5-2026-12-14/trace.log) | the `fences` run and its `--trace` file |
| [`harness-implicit.log`](in-fence-rpi5-2026-12-14/harness-implicit.log), [`trace2.log`](in-fence-rpi5-2026-12-14/trace2.log) | the `implicit-hold` run and its trace file |
| [`snaps-fences.log`](in-fence-rpi5-2026-12-14/snaps-fences.log), [`snaps-implicit.log`](in-fence-rpi5-2026-12-14/snaps-implicit.log) | `scripts/fence-step-snap.sh` logs of the two runs |
| [`000-baseline.jpg`](in-fence-rpi5-2026-12-14/000-baseline.jpg), [`010-after-fences.jpg`](in-fence-rpi5-2026-12-14/010-after-fences.jpg), [`020-after-implicit-hold.jpg`](in-fence-rpi5-2026-12-14/020-after-implicit-hold.jpg) | KVM stills (the address lines of the tty1 banner blacked out) |
| [`screen-frame.txt`](in-fence-rpi5-2026-12-14/screen-frame.txt), [`frame-judge.txt`](in-fence-rpi5-2026-12-14/frame-judge.txt) | `scripts/fence-frame-colour.py` output and the judge file made from it |
| [`skeleton-output.txt`](in-fence-rpi5-2026-12-14/skeleton-output.txt) | `scripts/fence-screen-page-skeleton.py` output for this run (its links point at a scratch directory) |
| [`lsmod-before.txt`](in-fence-rpi5-2026-12-14/lsmod-before.txt), [`lsmod-after.txt`](in-fence-rpi5-2026-12-14/lsmod-after.txt) | sorted `lsmod` before and after (identical) |
| [`dmesg-diff.txt`](in-fence-rpi5-2026-12-14/dmesg-diff.txt) | `dmesg` line counts before and after and their diff (no difference) |
| [`serial-console.txt`](in-fence-rpi5-2026-12-14/serial-console.txt) | what the serial console carried during the session |
| [`board-tmp.txt`](in-fence-rpi5-2026-12-14/board-tmp.txt) | `/tmp` comparison on the board |

## Build and board

- Commit: `02809aa681fed605caadb69d8f35e42a392c8c6f` (tip of `main` at the
  start of the item), built with `scripts/cross-aarch64.sh --locked -p
  composition-drm-harness --bin drm-harness` (static
  `aarch64-unknown-linux-musl`), 1941632 bytes, sha256
  `35f3620dcd418f7cf6c9bd9d07bbd1e60d8a3b327d816c8dddc23abc3a5dd36e`,
  checked again on the board after the copy. The binary is byte-identical to
  the one of the Raspberry Pi 4 run of the same day.
- Board: Raspberry Pi 5 Model B Rev 1.1; kernel `6.18.50+rpt-rpi-2712`, the
  same as on 2026-12-12.
- Card: `/dev/dri/card1` is `vc4` (harness `session ... driver=vc4
  master=yes`), `card0` is `v3d`. Connectors: `HDMI-A-1` connected,
  `HDMI-A-2` disconnected, `Writeback-1` and `Writeback-2` `unknown`. Output
  used: `HDMI-A-1`, id 94, 1920x1080, `refresh_mhz=60000`,
  `clock_khz=148500`; planes 83 (primary) and 107 (overlay).
- `fence-caps` (exit 0): 56 planes, every one `IN_FENCE_FD yes`; 4 CRTCs,
  every one `OUT_FENCE_PTR yes`.
- Work directory: one `mktemp -d` under `/tmp` on the board, holding the
  binary, `vgem-module-guard.sh` and `display-guard.sh`; removed afterwards.
  The harness ran as the ordinary lease user; `sudo -n` was used by the
  guard and for `dmesg` and a read-only `ls` of debugfs.
- No display unit was active (`display-guard.sh detect` printed nothing);
  `getty@tty1` stayed `active`.

## Fence source

Facts from the board (`source-facts.txt`): `/boot/config-6.18.50+rpt-rpi-2712`
says `# CONFIG_DRM_VGEM is not set`, `CONFIG_SYNC_FILE=y`,
`# CONFIG_SW_SYNC is not set`, `CONFIG_DEBUG_FS=y`;
`/sys/kernel/debug/sync` does not exist (listed with `sudo -n`); no file
named `vgem*` exists under the running kernel's module tree and
`modules.dep` has no vgem entry. Guard output (`vgem-guard.txt`):

```
VGEM-GUARD shipped=no loaded=no
VGEM-GUARD node=none
VGEM-GUARD not-shipped
VGEM-GUARD restored same-as-before=yes
```

`detect` exited 0, `load` exited 3 (not shipped), `restore` exited 0. No
module was loaded and no kernel config or other setting was changed. Neither
a vgem fence nor `DMA_BUF_IOCTL_EXPORT_SYNC_FILE` could be tried: that needs
the vgem node. This agrees with
[`fence-source-rpi-2026-12-14.md`](fence-source-rpi-2026-12-14.md). The
harness lines:

```
FENCE-SOURCE none reason=vgem-not-loaded
FENCE-WRITEBACK present (not used)
```

Had vgem been loaded, a PASS would come from a vgem BO fence that the
harness signals, which is **not a producer**; here there is no fenced PASS.

## Command

On the board, in the work directory, with the ssh output piped on the host
through `scripts/fence-step-snap.sh --baseline <label> <outdir>`:

```
sh ./display-guard.sh run --drm-master <dir>/guard.state -- \
  ./drm-harness --device /dev/dri/card1 --connector HDMI-A-1 --profile generic \
  --fence-source vgem --trace <dir>/trace.log fences
```

and the same with `implicit-hold` in place of `fences` (trace file
`trace2.log`). Both exited 3 (none failed, some BLOCKED). The default
`--hold-ms 5000` and `--repeats 20` were not used: the fenced scenarios did
not run. One run each.

## Verdicts

Every VERDICT and SUMMARY line, verbatim from `harness.log`:

```
VERDICT fence-hold BLOCKED no fence source
VERDICT fence-signal BLOCKED no fence source
VERDICT fence-error BLOCKED no fence source
VERDICT fence-badfd PASS refused before commit, frame A stayed: negative=errno 22; closed=errno 22; not-sync-file=errno 22
VERDICT fence-timeout BLOCKED no fence source
SUMMARY passed=1 failed=0 blocked=4
```

Implicit hold, verbatim from `harness-implicit.log`:

```
VERDICT implicit-hold BLOCKED no fence source
```

Mapping: F1 `fence-hold` BLOCKED, F2 `fence-signal` BLOCKED, F3a
`fence-error` BLOCKED, F3b `fence-badfd` PASS, F4 `fence-timeout` BLOCKED,
implicit hold BLOCKED. F3b records, verbatim:

```
fence_badfd case=negative value=-2 path=test-only refused=true result=EINVAL
fence_badfd case=closed value=7 path=test-only refused=true result=EINVAL
fence_badfd_engine error=Backend(Platform(22))
fence_badfd case=not-sync-file value=7 path=engine refused=true result=EINVAL
fence_badfd_result a_stayed=true b_usable=yes
```

A closed descriptor gives `EINVAL` on vc4, as on 2026-12-12.

- **F2 latency, F4 fields, hold timing:** not measured (no fence was taken).
- **Trace:** `trace.log` 13 lines; `drm-harness trace-check` on the board
  exit 0: `hdr 1`, `check 3`, `validate 3`, `commit 2`, `commit_ok 2`,
  `latched 2`, `released 2`, every other count 0. Harness:
  `trace lines=13 failed=0`. `trace2.log` (implicit hold) holds only its
  header line, `trace-check` exit 0: nothing was committed.
- **check-fence-order:** not run; with no `FENCE-SIGNAL` line there is no
  order to check.

## §7 cause for each FAIL

No scenario FAILED, so no §7 cause applies. Whether vc4 on this kernel holds
a commit on an unsignalled `IN_FENCE_FD` (F1) or on a dma-buf's implicit
write fence (implicit hold) stays unobserved.

## Screen

The KVM captured the board's HDMI output at 1920x1080 throughout. Stills
were taken with the KVM's screenshot tool, because this session had no
HTTP login for `scripts/kvm-snapshot.sh` (no `HWL_KVM_*` variables); the
harness output still went through `fence-step-snap.sh`, with a snapshot
command that only fails, to show which step records came by. Its logs hold
only the failed baseline line (`status=2 file=-`): no `fence-hold-*`,
`fence-timeout-*` or `implicit-hold-*` step record was printed, since those
scenarios were BLOCKED before committing anything. The only step records
were F3b's `fence-badfd-a` and `fence-badfd-b-unfenced`, 62 ms apart (observed 2026-12-14,
harness `t_ns`), too short to catch with a still.

| Still | Taken | Judged (`fence-frame-colour.py`) | Screen content |
| --- | --- | --- | --- |
| [`000-baseline.jpg`](in-fence-rpi5-2026-12-14/000-baseline.jpg) | before the session | `none` (judge file: no-picture) | tty1 login console |
| [`010-after-fences.jpg`](in-fence-rpi5-2026-12-14/010-after-fences.jpg) | after the `fences` run | `none` (judge file: no-picture) | tty1 login console, unchanged |
| [`020-after-implicit-hold.jpg`](in-fence-rpi5-2026-12-14/020-after-implicit-hold.jpg) | after the `implicit-hold` run | `none` (judge file: no-picture) | tty1 login console, unchanged |

`fence-frame-colour.py` reports `none` for a dark, near-uniform picture. That
is the text console here: a signal was present, but neither test frame was
on screen. Frame A during a hold and frame B after a signal were not seen,
because no hold took place. Screen verdicts, as the skeleton gave them
(`skeleton-output.txt`; the run date was added to each line):

```
SCREEN-HELD NOT-MEASURED no still was taken in this window (not measured; run of 2026-12-14)
SCREEN-SIGNALLED NOT-MEASURED no still was taken in this window (not measured; run of 2026-12-14)
```

The same holds for the implicit hold: frame A during the hold and frame B
after the signal were not measured.

## Console and kernel messages

The serial console was held for the whole session and carried no byte from
the first harness step to the end of the vgem restore. That means no oops,
warning or panic text appeared. One CR afterwards was answered by the login
prompt (`serial-console.txt`). Over ssh, `dmesg` had 585 lines before and
after, and the diff was empty (`dmesg-diff.txt`). ssh held throughout.

## Leaving the board as found

- `vgem-module-guard.sh restore`: `VGEM-GUARD restored same-as-before=yes`,
  exit 0. `lsmod` before and after are identical.
- display-guard printed `DISPLAY-GUARD none` before and after each run; no
  unit was stopped. Afterwards `getty@tty1` was `active`, `HDMI-A-1` was
  connected, and no `drm-harness` process was left.
- The work directory under `/tmp` was removed. The `/tmp` listings differ
  only by that directory (`board-tmp.txt`). Nothing was mounted, no module
  was loaded, and the board was not rebooted.

## What would make this board take a fence

Unchanged from the 2026-12-12 page: a kernel with `CONFIG_DRM_VGEM=m`
(then `--fence-source vgem` plus the guard would apply as written) or
`CONFIG_SW_SYNC=y`. Both are a kernel change, which this plan excludes.
