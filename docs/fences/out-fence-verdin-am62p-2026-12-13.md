# Out-fence board run on verdin-am62p (AM62P, tidss, Torizon), observed 2026-12-13

One `drm-harness out-fence-timing` series (120 frames), one `drm-harness
fence-caps` probe and the `fence_chain` example on the Toradex Verdin AM62P
under Torizon OS, plan #428 item `board-verdin-am62p-fences`; the mode is in
[`out-fence-request.md`](out-fence-request.md) §7. This is the A53 Linux
`tidss` display driver on `/dev/dri/card0`. It is not the R5F firmware, not
yakogl and not the M3-03 display path. All results below are observed
2026-12-13 (board `date -u`, 03:02Z) unless tagged otherwise. This is
portability evidence only: it claims nothing about M1, M2 or M3.

An out-fence comes from the kernel (the CRTC's `OUT_FENCE_PTR`), so this run
needs no `sw_sync` (this kernel has none, see the in-fence page).

**Short result (observed 2026-12-13).** `out-fence-timing` PASSed and
`fence_chain` exited 0 with all 8 frames latched. CRTC 38 (`LVDS-1`) lists
`OUT_FENCE_PTR`. Frame 0 was the modeset, whose fence was already signalled
when the commit returned. On frames 1 to 119 the out-fence `sync_file` and the
page-flip event were readable in the same poll wakeup (119 of 119,
`fence_minus_flip_ns` 0), and the kernel's own fence signal timestamp was 4 to
987 ns (median 503 ns) after the event's timestamp. Every replaced buffer got
its release fence (119 seen, 0 missing). In `fence_chain` frames 1 to 7 each
took the out-fence of the frame before as in-fence and latched. These match
the release-producer run of earlier the same day on this board
([`release-producer-verdin-am62p-2026-12-13.md`](release-producer-verdin-am62p-2026-12-13.md):
min 1, median 482, max 994 ns). The board stayed on its Torizon boot chain and
`am62p-torizon-check.sh` printed `TORIZON UP` after the session.

VERDICT out-fence-timing PASS 120 frames: flip, out-fence and release fences seen (times reported, not judged)

The line above is the harness's last output line, quoted verbatim (observed
2026-12-13). `fence_chain` prints no VERDICT line; this one is written here
from its output (`fence-chain.txt`, exit 0, observed 2026-12-13):

VERDICT fence-chain PASS 8 frames, each held by the out-fence of the one before, all latched (from fence-chain.txt, exit 0)

Evidence directory: `3ec4792b:docs/fences/out-fence-verdin-am62p-2026-12-13/` (the run's files were removed from the repository on 2026-12-21; only [`fence-caps.txt`](out-fence-verdin-am62p-2026-12-13/fence-caps.txt) is still here).
It holds no address, host name, serial number or credential; the work
directory's name is replaced by `<dir>`.

| File | What |
| --- | --- |
| `build.txt` | commit, toolchain, sizes, sha256 |
| `source-facts.txt` | read-only board and fence-source facts |
| `fence-caps.txt` | `drm-harness fence-caps --device /dev/dri/card0` output and exit code |
| `out-fence-timing.txt` | `out-fence-timing --device /dev/dri/card0 --frames 120` inside `display-guard.sh run --drm-master`: every record, the summary, the VERDICT, guard lines and `exit=0` |
| `out-fence-timing-summary.txt` | `python3 -I scripts/out-fence-timing-summary.py out-fence-timing.txt` on the host, exit 0 |
| `fence-chain.txt` | `fence_chain /dev/dri/card0 --frames 8` inside `display-guard.sh run --drm-master`, `exit=0` |
| `run-output.txt` | the whole session: commands, times, guard lines and exit codes of every step |
| `dmesg.txt` | the kernel lines that were new during the session (7) |
| `container-before.txt`, `container-stop.txt`, `container-after.txt` | `docker ps`, the processes holding `card0`, `display-guard.sh detect`, and the `docker stop` / `docker start` results |
| `torizon-check-before.txt`, `torizon-check-after.txt` | `scripts/am62p-torizon-check.sh` over ssh before and after, `rc=` last |
| `state-snapshot-before.txt`, `state-snapshot-after.txt`, `state-snapshot-compare.txt` | `scripts/am62p-state-snapshot.sh` snapshots and their comparison (`SAME`) |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls /tmp` before the work directory was made and after it was removed |

## Build and board

- Commit `88355a06582ca8ea50030b9564629a9f545ddf31` (tip of `main`), built
  with `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness
  --bin drm-harness` (static `aarch64-unknown-linux-musl`, 1880776 bytes,
  sha256 `6375043a6294c5eeba8801dd7be6afc6a810e81b0416289ac626ebb62497ad93`)
  and `... -p composition-drm --example fence_chain` (814152 bytes, sha256
  `c0b7ccdc903540ba0e776130d844eba167872dc18c4a01ed504489b805c2102b`), both
  checked again on the board after the copy. This build has the kernel
  timestamp fields (`t_fence_kernel_ns`, `kernel_fence_minus_flip_ns`).
- Board: Toradex Verdin AM62P WB on Dahlia Board, Torizon OS 7.6.1+build.38
  (scarthgap), variant Docker; kernel `6.6.138-7.6.1` (Toradex vendor kernel),
  observed 2026-12-13.
- Card `/dev/dri/card0`, driver `tidss`; `card1` is `pvrsrvkm`. The only
  connector is `LVDS-1`, `connected`. The harness took output 38
  (`out_fence_timing_output output=38 width=1024 height=600`), the CRTC the
  in-fence run paired with `LVDS-1` at 1024x600, `refresh_mhz=58843`.
  `fence_chain` also used output 38.
- User: the ordinary lease user, over ssh; sudo only to read which processes
  held `card0` (`/proc/*/fd`, read-only). Work directory: one `mktemp -d`
  under `/tmp`, removed afterwards.

## Property probe

`drm-harness fence-caps --device /dev/dri/card0`, exit 0 (observed
2026-12-13, `fence-caps.txt`):

```
plane 31: IN_FENCE_FD yes
plane 41: IN_FENCE_FD yes
crtc 38: OUT_FENCE_PTR yes
```

## Command

On the board, in the work directory, after `docker stop slint-fx-demo`:

```
sh ./display-guard.sh run --drm-master <dir>/g-oft.state -- \
  ./drm-harness out-fence-timing --device /dev/dri/card0 --frames 120
sh ./display-guard.sh run --drm-master <dir>/g-chain.state -- \
  ./fence_chain /dev/dri/card0 --frames 8
```

Times (board `date -u`, observed 2026-12-13): `out-fence-timing` 03:02:28Z to
03:02:32Z, `fence_chain` 03:02:32Z to 03:02:33Z. Exit codes: fence-caps 0,
out-fence-timing 0, `fence_chain` 0.

## Summary and figures

Harness summary, verbatim from `out-fence-timing.txt` (observed 2026-12-13):

```
out_fence_timing_summary frames=120 flips=120 fences=120 fence_at_commit=1 same_wakeup=119 fence_after_flip=1 fence_before_flip=0 release_fences=119 release_missing=0 fence_minus_flip_ns_min=0 fence_minus_flip_ns_median=0 fence_minus_flip_ns_max=15350 kernel_fence_minus_flip_ns_min=4 kernel_fence_minus_flip_ns_median=503 kernel_fence_minus_flip_ns_max=987
```

Figures from `out-fence-timing-summary.txt` and the per-frame records:

| Figure | Value | Observed |
| --- | --- | --- |
| Records (frame 0, the modeset, included) | 120, every one with `out_fence=yes` | observed 2026-12-13 |
| Frames 1 to 119: fence readable in the same wakeup as the flip event | 119 of 119 | observed 2026-12-13 |
| Frames 1 to 119: `fence_minus_flip_ns` (user-space poll) | min 0, median 0, p99 0, max 0 | observed 2026-12-13 |
| Frames 1 to 119: `kernel_fence_minus_flip_ns` (fence signal timestamp minus event timestamp) | min 4, median 503, p99 977, max 987 ns | observed 2026-12-13 |
| Frame 0 (modeset): `fence_at_commit=yes`, `fence_minus_flip_ns` | 15350 ns, `kernel_fence_minus_flip_ns` 5 ns | observed 2026-12-13 |
| Release fences (frames 1 to 119) | 119 seen, 0 missing; frame 0 has none (nothing was replaced) | observed 2026-12-13 |
| Release fd readable minus out-fence readable (frames 1 to 119) | 0 ns on every frame (same wakeup) | observed 2026-12-13 |
| Flip readable in user space after the event's kernel timestamp (all 120) | min 68642, median 104895, p99 283558, max 299427 ns | observed 2026-12-13 |
| Commit return to flip wakeup (frames 1 to 119) | min 15043183, median 16122270, max 16381600 ns | observed 2026-12-13 |
| vblank `sequence` step from frame 1 on | exactly 1 every frame (no gap) | observed 2026-12-13 |

The one `fence_after_flip` frame is frame 0, the modeset: the fence was
already readable when the commit returned, and its `fence_minus_flip_ns` is
the time from the end of the commit to the first poll, not a fence-against-flip
difference. Between frame 0 and frame 1 there is a gap of about 2.0 s
(2003241193 ns, observed 2026-12-13), the harness's wait after the modeset
(read from source in the OK3572-C page), not the kernel.

These are times seen from user space plus the kernel's own timestamps. Inside
the kernel, the order of the fence signal and the page-flip event cannot be
seen from user space. The run passes and reports these times; it does not
judge them.

## fence_chain

`fence_chain /dev/dri/card0 --frames 8`, exit 0 (observed 2026-12-13), first
lines of `fence-chain.txt`:

```
IN_FENCE_FD listed on 2 of 2 planes
OUT_FENCE_PTR listed on output OutputId(38): true
OUT_FENCE_PTR is requested on commits for output OutputId(38) (required: a missing property would be refused): frame N's out-fence feeds frame N+1
```

Then `frame 0: submitted SubmissionId(1), in-fence none`, and for frames 1 to
7 `submitted ... in-fence frame N-1 out-fence`, each followed by `latched`.
The chain ran with tidss's real out-fence. Each in-fence was the out-fence of
an earlier frame, which is already signalled or signals at the next vblank, so
this is not a test of tidss holding a commit on a pending `IN_FENCE_FD` for a
long time. It prints no timing, so the hold time of each frame is not
known from this run.

## Compared with am62p-tidss-source.md

[`am62p-tidss-source.md`](am62p-tidss-source.md) read mainline v6.12; this
board runs the vendor `6.6.138-7.6.1`, so each match is on this kernel only.
The source note inferred that the out-fence signals when
`drm_crtc_send_vblank_event` runs in `tidss_crtc_finish_page_flip`: on frames
1 to 119 the fence was readable in the same wakeup as the flip event and its
kernel timestamp was 4 to 987 ns after the event's (observed 2026-12-13),
consistent with the note. For a modeset the note read that the event is sent
at once from `atomic_enable`: frame 0 had `fence_at_commit=yes`, also
consistent. The kernel-internal order itself was not seen.

## Torizon boot chain and leaving the board as found

Observed 2026-12-13, for the whole session (details on the in-fence page):

- No U-Boot environment, ostree, kernel, device-tree, firmware or remoteproc
  change, no driver unbind, no package, no reboot.
- `scripts/am62p-torizon-check.sh` over ssh before and after: both
  `TORIZON UP`, `rc=0`, same boot id `3b95f296-0ad8-4a7f-ab92-6d3c09c68bf4`
  (`PROC_UPTIME` 371 s before, 437 s after).
- `scripts/am62p-state-snapshot.sh compare`: `SAME`.
- `slint-fx-demo` stopped with `docker stop` before the runs and started again
  with `docker start` from the session script's EXIT trap (exit 0;
  `.State.Running` `true`, `shader-effects` holds `card0` again,
  `container-after.txt`). Every `display-guard.sh` line was `DISPLAY-GUARD
  none`.
- `dmesg.txt`: 7 new lines, six from the container network at `docker stop`
  and one `memfd_create()` note for `drm-harness`; none from `tidss`, the DSS
  or remoteproc.
- Work directory removed; no `drm-harness` process left; `ls /tmp` the same
  as before the session.

Final verdict line of `am62p-torizon-check.sh`, verbatim (observed 2026-12-13):

```
TORIZON UP
```

## Not measured

- The order of fence signal and event inside the kernel (method limit).
- Latency under load, other frame counts, other outputs than `LVDS-1`, other
  kernels.
- Per-frame hold time in `fence_chain`.
- The `--producers external` release path: that is the release-producer page
  of the same day, not this run.
- The screen: not observed (no camera or KVM on this board).
- It is Linux tidss on the A53 cores, not the R5F, yakogl or the M3-03 scenes,
  and it claims nothing about M1, M2 or M3.
