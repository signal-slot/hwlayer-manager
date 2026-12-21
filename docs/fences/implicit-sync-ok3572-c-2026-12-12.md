# Implicit-sync board run on OK3572-C (RK3572, VOP2), observed 2026-12-12

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

One `drm-harness implicit` session (scenarios `implicit-hold` and
`implicit-override`, built from `docs/fences/implicit-sync.md`) on the Forlinx
OK3572-C (Rockchip RK3572, VOP2, Forlinx vendor kernel 6.12.58), plan #422 item
`ok3572-implicit`. All results below are observed 2026-12-12 (board `date -u`,
run started 16:16:41Z) unless tagged otherwise. This is
portability evidence only: it never counts toward M1, M2 or M3.

**Short result.** Both scenarios PASSED. `implicit-hold`: frame B, committed
with no `IN_FENCE_FD` while an unsignalled write fence sat on B's exported
dma-bufs, did not latch for 5000 ms, and frame A's buffers were not released;
B latched 15.937 ms after the signal (observed 2026-12-12).
`implicit-override`: frame B, committed with an already signalled
`IN_FENCE_FD` while the implicit write fence on its dma-bufs was unsignalled,
latched 16.344 ms after the commit (observed 2026-12-12), so the explicit
fence overrode the implicit one on this kernel. The fence is from a `sw_sync`
timeline, **not a producer**: the result says how this vendor kernel's VOP2
commit path treats a `dma_resv` write fence imported with
`DMA_BUF_IOCTL_IMPORT_SYNC_FILE`, nothing about a GPU, decoder or camera. The
screen was not observed (the KVM tool server did not connect, see "Screen and
console"); every verdict comes from the log and trace.

Evidence directory: `implicit-sync-ok3572-c-2026-12-12/`.

| File | What |
| --- | --- |
| `run-output.txt` | ssh output of the run: `fence-caps`, weston stop, display-guard, weston start, connector status |
| `harness.log` | the `implicit` run (redacted) |
| `trace.log` | the `--trace` file (23 lines) |
| `trace-check.txt` | `drm-harness trace-check` on the board, and the last four `dmesg` lines |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls -la /tmp` on the board before the work directory was made and after it was removed |
| `after.txt` | the work directory's content before removal, `/tmp` and the `sw_sync` debugfs directory after |
| `aborted-first-attempt/` | a first attempt that failed `not DRM master`, kept as found (see "Leaving the board as found") |

## Build and board

- Commit: `f5b8c975501f3b25b09a5b50a673df9a27739282` (tip of `main`), built
  with `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin
  drm-harness` (static `aarch64-unknown-linux-musl`, 1880776 bytes, sha256
  `6375043a6294c5eeba8801dd7be6afc6a810e81b0416289ac626ebb62497ad93`, checked
  again on the board after the copy).
- Board: Forlinx OK3572-C, factory image Buildroot 2025.02.7 (see
  [`../observed/ok3572-c-2026-12-12.md`](../observed/ok3572-c-2026-12-12.md)),
  kernel `6.12.58`, no systemd.
- Card `/dev/dri/card0`, driver `rockchip`, `master=yes`. Output: connector
  `HDMI-A-1`, CRTC 94, 1920x1080, `refresh_mhz=60000`, `clock_khz=148500`.
  Every frame used plane 59 (primary, frame bottom) and plane 149 (overlay,
  top).
- `fence-caps` (exit 0): all eight planes `IN_FENCE_FD yes`, CRTCs 94 and 141
  `OUT_FENCE_PTR yes`, as in
  [`in-fence-ok3572-c-2026-12-12.md`](in-fence-ok3572-c-2026-12-12.md).
- User: root. Work directory: one `mktemp -d` under `/tmp`.

## Fence source

The harness lines, verbatim:

```
FENCE-SOURCE sw_sync reason=opened
```

`sw_sync` is the software timeline of the vendor kernel (see
[`in-fence-ok3572-c-2026-12-12.md`](in-fence-ok3572-c-2026-12-12.md) "Fence
source"). The fence is attached to the exported dma-buf as a write fence; no
producer signals it, the harness does. These passes are not a producer test.

## Command

```
sh ./display-guard.sh run --drm-master <dir>/guard.state -- \
  ./drm-harness --device /dev/dri/card0 --connector HDMI-A-1 --profile generic \
  --trace <dir>/trace.log --hold-ms 5000 implicit
```

Exit 0 (`SUMMARY passed=2 failed=0 blocked=0`), run after
`/etc/init.d/S49weston stop` (checked with `pidof`, empty).

## Verdicts

```
VERDICT implicit-hold PASS no latch for 5000 ms with an unsignalled implicit write fence, frame A kept on its planes; B latched 15.937 ms after the signal
VERDICT implicit-override PASS frame B latched 16.344 ms after the commit with a signalled IN_FENCE_FD while the implicit write fence was unsignalled: the explicit fence overrides it
SUMMARY passed=2 failed=0 blocked=0
```

- **implicit-hold.** `implicit_fence scenario=implicit-hold point=1
  access=write dmabufs=2`; commit record `commit step=implicit-hold-b
  submission=2 fenced=no implicit=write planes=59,149`; then
  `implicit_hold hold_ms=5000 b_latched_in_hold=false a_released_in_hold=false
  b_dropped=false signal_to_latch_ms=15.937` (observed 2026-12-12). The commit
  was accepted (not refused) and held in the kernel until the signal. One
  refresh period at 60 Hz is 16.7 ms (inferred from the mode); the explicit-fence
  figures of the in-fence page were 16.0 to 16.2 ms (observed 2026-12-12).
- **implicit-override.** `implicit_explicit_fence scenario=implicit-override
  point=2 signalled=yes`, then the same write fence on B's dma-bufs (`point=3`,
  unsignalled); commit `fenced=yes`; `implicit_override hold_ms=5000
  commit_to_latch_ms=16.344 a_released_before_latch=true b_dropped=false
  signal_to_latch_ms=none`. The write fence was never signalled during the
  scenario (`signal_to_latch_ms=none`), so B latching proves the commit did not
  wait for it. The record field `a_released_before_latch=true` is quoted as
  printed; what the harness counts as released before the latch is not
  analysed here.
- The `implicit_import` and `implicit_export` records of the harness notes did
  not appear as separate lines in this log; the export of the dumb buffers
  through PRIME and `IMPORT_SYNC_FILE` evidently worked, since the
  `implicit_fence` lines and the hold itself are present (inferred from the
  log).
- **Trace:** 23 lines; `trace-check` on the board: `commit 4`, `commit_ok 4`,
  `commit_err 0`, `latched 4`, `released 6`, `dropped 0`, `latch_timeout 0`,
  `device_lost 0`, exit 0. Harness: `trace lines=23 failed=0`.
- **Cleanup record:** `fence_cleanup signalled_to=3 result=ok`.

## What this says about this kernel's VOP2 prepare_fb

`docs/fences/implicit-sync.md` read mainline v6.6 and inferred that without
`IN_FENCE_FD` the atomic helper's `prepare_fb` (`drm_gem_plane_helper_prepare_fb`
for a GEM driver) takes the `dma_resv` write fence into the plane state, and
that an `IN_FENCE_FD` makes the helper skip that step. This run observed
exactly that behaviour on the 6.12.58 Forlinx vendor kernel through the
`rockchip-vop2` driver: a write fence imported into the dma-buf holds a commit
without `IN_FENCE_FD`, and a given `IN_FENCE_FD` makes the commit ignore it.
Which code path in this vendor tree does it (the stock GEM helper or a Forlinx
variant) is not determined; the vendor source was not read, and the mainline
reading is not cited as the cause. A page
`implicit-sync-prepare-fb-source.md` was not present at this commit, so no
comparison with it was made.

## Screen and console

Screen not observed. The KVM's MCP tool server failed to connect for this
session (connect timeout), so no screenshot was taken during the hold or after
the signal. Picture verdicts (frame A during the hold, frame B after the
signal) are not observed. The harness's "frame A kept" means the engine saw no
latch of B and no release of A, not that the panel was looked at.

Serial console: not used; kernel messages were taken over ssh. `dmesg` was
saved after weston stopped and again after the harness ended: no new kernel
line between the two (no WARNING, BUG or error). The last four lines of the
log afterwards are VOP2 and DSI messages from before the run
(`trace-check.txt`). ssh held throughout, so no console or power recovery was
needed.

## Leaving the board as found

- A first attempt (`aborted-first-attempt/`, started 16:16:28Z) used the wrong
  subcommand form for `fence-caps` and started the harness while weston was
  still running (`pidof` after the stop still showed it, the stop returns
  before the process is gone). Both scenarios reported `FAIL not DRM master
  (Resource busy)`; nothing was committed. The board's `S49weston start` brought
  weston back, then the real run above followed with a wait loop on `pidof`.
  Those FAIL lines are not a verdict about the kernel and are not counted.
- display-guard printed `DISPLAY-GUARD no-systemd: units not managed` before
  and after the harness: the board has no systemd, so the guard restored
  nothing. Weston was stopped and started by hand with its init script
  (`S49weston stop` exit 0; `S49weston start` exit 0). Afterwards, from
  `run-output.txt`:

  ```
  after: weston running
  after: weston-desktop-shell running
  card0-DSI-1 connected
  card0-HDMI-A-1 connected
  card0-Writeback-1 connected
  ```

  Weston logged the HDMI-A-1 output enabled at 1920x1080@60.0 again.
- `/tmp` before and after the work directory: the same 5 entries.
- Nothing mounted, no module loaded, board not rebooted, no power control used.

## What this does not show

Not measured: the picture on the screen during or after the hold; a producer
(GPU, decoder, camera) fence on the dma-buf, since the GPU is not a DRM driver
on this image; the read-fence case; the vendor source path of the wait; any
run of the same scenarios on another kernel or board; dumb-buffer export on
other VOP2 trees. The `implicit-hold` latency is one sample (n=1), not a
distribution.
