# v3d producer fence run on the reTerminal (CM4, BCM2711, V3D 4.2, vc4 display), observed 2026-12-20

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

The first board session of `drm-harness v3d-probe` and of the fence and
implicit-sync scenarios with `--fence-source v3d` on the Seeed reTerminal
(Raspberry Pi Compute Module 4, the same SoC and GPU as the Pi 4). Plan #476,
item `reterminal-v3d-first`. The preflight is
[`v3d-preflight-reterminal-2026-12-20.md`](v3d-preflight-reterminal-2026-12-20.md);
the Pi 4 pages this is compared with are
[`v3d-producer-run-rpi4-2026-12-19.md`](v3d-producer-run-rpi4-2026-12-19.md) and
[`v3d-producer-run-rpi4-rerun-2026-12-19.md`](v3d-producer-run-rpi4-rerun-2026-12-19.md).
The design is [`v3d-producer-design.md`](v3d-producer-design.md).

The board has no sw_sync and no vgem (preflight;
[`in-fence-reterminal-2026-12-12.md`](in-fence-reterminal-2026-12-12.md) found
F1, F2, F3a and F4 BLOCKED `no fence source`), so a v3d job fence is **the first
in-fence this board can actually hold**.
Every result below was observed 2026-12-20 (board `date -u`: script start
`Sun 20 Dec 19:31:54 UTC 2026`, script end `19:32:51 UTC`) unless it is tagged
otherwise.
This page is portability evidence only. It makes no M1, M2 or M3 claim and counts toward none of them.

**The screen was not observed.** The KVM of this board (kvm-reterminal) is away,
no KVM was leased, and no frame was captured; nothing else captures the
built-in panel or HDMI. Every display statement below comes from the harness
log and from read-only DRM state, never from a picture. The serial console was
held for the session only to watch and to recover; it received no output during
the session (observed 2026-12-20).

**Short result: PASS.** The v3d source opened in all four harness processes
(`FENCE-SOURCE v3d reason=opened`), the probe passed all eight checks, and vc4
took a real GPU producer fence as `IN_FENCE_FD`: F1 (fence-hold), F2
(fence-signal, `violations=0`), F3a (fence-error), F3b (fence-badfd) and F4
(fence-timeout) PASS, implicit-hold and implicit-override PASS. The summary is
`V3D_RUN_VERDICT PASS v3d source, 8 probe checks and 7 scenarios PASS`.
The hold-limit run (`--hold-ms 12000`) gave the expected BLOCKED naming 10000 ms.

**Reset pairs: three, as on the Pi 4, and accounted for.** `dmesg-diff.txt` has
three `Resetting GPU for hang.` / `V3D_ERR_STAT: 0x00001000` pairs, the same
count and the same spacing as the Pi 4 rerun. Matching their times against the
harness timestamps (see "GPU resets") puts them at the probe's `stall-status`,
F3a of the 5000 ms `fences` run, and F3a of the 12000 ms hold-limit run, which
runs F3a too. The "extra" pair is that third F3a (inferred from timestamps).

Evidence directory:
`v3d-producer-run-reterminal-2026-12-20/`
(raw outputs; every file passed `scripts/redact-board-log.sh` unchanged, and the
directory passes `scripts/check-no-board-secrets.sh`).

| File | What |
| --- | --- |
| `environment.txt` | kernel, DRM nodes and drivers, connector status, v3d `dmesg` before (script step 1) |
| `fence-caps.txt` | `drm-harness fence-caps --device /dev/dri/card0` |
| `v3d-probe.txt` | `drm-harness v3d-probe --render-node /dev/dri/renderD128 --hold-ms 5000` (all eight checks) |
| `fences.txt`, `fences-trace.txt` | `fences --device /dev/dri/card0 --fence-source v3d --hold-ms 5000 --trace ...` |
| `fences-hold12000.txt` | `fences --fence-source v3d --hold-ms 12000` (the hold-limit BLOCKED) |
| `implicit-sync.txt` | `implicit --fence-source v3d --hold-ms 5000` |
| `dmesg-diff.txt` | v3d and `Resetting GPU for hang` `dmesg` lines new since step 1 |
| `fence-order.txt` | `check-fence-order.sh` on the board (run by the script) |
| `exit-status.txt` | the script's per-step status |
| `summary.txt` | `scripts/v3d-run-summary.py --probe --fences --implicit` on the host |

## Build and board

- Commit built: `f2f5f4c5c3ced270335a3656c875bb904fade739` (tip of `main` when
  this item started; it contains the F2 judge fix `2048e55a` and the v3d source
  fixes). Built with `scripts/cross-aarch64.sh --locked -p
  composition-drm-harness --bin drm-harness` (toolchain route `rustup`, rustc
  1.100.1, aarch64 musl, static; `file`: ELF 64-bit LSB executable, ARM aarch64,
  statically linked; 2184216 bytes, sha256
  `7bd7fd3cd85d5e75f386ec145652881414867c46c9e71fbb8a35bc1d5bd4ff45`, the same
  hash on the board after the copy). No code was changed to run any of this.
- Kernel: `6.12.47+rpt-rpi-v8` (Raspberry Pi OS, 64-bit userland). Up 1 day
  12 h at the start; **not rebooted for this run**.
- DRM nodes (`environment.txt`): `card0` driver `vc4-drm`, `card1` and
  `renderD128` driver `v3d` — the reverse card order of the Pi 4. Probe ident:
  `gen=42` (V3D 4.2), `csd=1 cpu_queue=1 multisync=1`, `reset_counter=na` (no
  reset counter on 6.12, as the design expects; read from source).
- Connectors before the run: `card0-DSI-1 status=connected`,
  `card0-HDMI-A-1 status=connected`, `card0-HDMI-A-2 status=disconnected`,
  `card0-Writeback-1 status=unknown` (`connectors: 4 total, 2 connected`).
  Nothing was forced. The harness selected HDMI-A-1 (CRTC 102, 1920x1080 at
  60 Hz, `clock_khz=148500`) and left DSI-1 (CRTC 90, 720x1280) unselected; the
  frames used planes 91 (primary) and 127 (overlay). HDMI-A-1 has a sink
  connected (sysfs status); what that sink is was not measured.
- Fence caps: every vc4 plane shows `IN_FENCE_FD yes`, every CRTC
  `OUT_FENCE_PTR yes` (`fence-caps.txt`).
- Boot target `multi-user.target`, a tty console, no display server (the Slint
  demo launcher unit is stopped and disabled). `display-guard.sh` printed
  `DISPLAY-GUARD none` for both stop and restore.
- `environment.txt` held no `Resetting GPU for hang.` line before the run, so
  every reset pair in `dmesg-diff.txt` is from this session. Its `Modules linked
  in:` lines belong to older kernel warnings described in the preflight page.

## Procedure

1. On the host: the build above. Then `drm-harness`, `v3d-board-run.sh`,
   `display-guard.sh`, `check-fence-order.sh` and `redact-board-log.sh` were
   copied into one scratch directory under the board's `/tmp`.
2. On the board, as the login user (in groups `video` and `render`; no root):
   `HOLD_MS=5000 DEVICE=/dev/dri/card0 RENDER_NODE=/dev/dri/renderD128
   sh v3d-board-run.sh ./drm-harness <dir>/out`. Script exit 0. Per-step status
   (`exit-status.txt`): `fence-caps 0`, `v3d-probe 0`, `fences 0`,
   `fences-hold12000 3`, `implicit-sync 0`, `check-fence-order 0`. (`3` is the
   harness's BLOCKED status; on the Pi 4 rerun this step gave `1` because of
   its F2 FAIL.)
3. Fetched everything, removed the scratch directory on the board, ran
   `scripts/v3d-run-summary.py` on the host, and passed every file through
   `scripts/redact-board-log.sh` (no file changed).

No module was loaded, no connector was forced, and no udev or seat setting was
touched.

## Results

### Source lines

All four harness processes opened the v3d source. `fences.txt`,
`fences-hold12000.txt` and `implicit-sync.txt` each printed:

```
FENCE-SOURCE v3d reason=opened
```

with their own calibration lines (in that order):

```
V3D-SOURCE gen=42 block_bytes=4096 segments=890313 segment_us=16.8 runout_ms=15000 release_ms=0.997
V3D-SOURCE gen=42 block_bytes=4096 segments=889478 segment_us=16.9 runout_ms=15000 release_ms=0.969
V3D-SOURCE gen=42 block_bytes=4096 segments=886958 segment_us=16.9 runout_ms=15000 release_ms=0.978
```

The Pi 4 rerun gave 16.9 to 17.0 µs per segment and 0.960 to 1.186 ms release
latency (observed 2026-12-19 on that page): the same shape on the same GPU. No
process hit `v3d-calibration-failed-too-fast`. `fences.txt` records
`fence_source source=v3d hold_limit_ms=10000`.

### V3D-PROBE lines

`v3d-probe.txt` (script step 3, hold 5000 ms, all eight checks, exit 0):

```
FENCE-SOURCE v3d reason=opened
V3D-PROBE ident PASS gen=42 csd=1 cpu_queue=1 multisync=1 reset_counter=na
V3D-PROBE calibrate PASS block_bytes=4096 segment_us=16.9 segments=889840 runout_ms_expected=15000
V3D-PROBE hold PASS held_ms=5000 status=0
V3D-PROBE cpu-release PASS signal_ms=0.943 status=1
V3D-PROBE progress PASS held_ms=5000 resets=na
V3D-PROBE runout PASS runout_ms=15065 expected_ms=15000 floor_ms=12000 status=1 resets=na
V3D-PROBE stall-status PASS error_ms=992 status=-125 resets=na
V3D-PROBE after-stall PASS signal_ms=0.940 status=1
```

- **hold** and **progress** each held a job pending for the full 5000 ms.
- **runout** ran 15065 ms against the expected 15000 ms (Pi 4 rerun: 15242 ms).
- **cpu-release** signalled 0.943 ms after the CPU store, **after-stall**
  0.940 ms (Pi 4 rerun: 1.107 and 1.249 ms).
- **stall-status**: `status=-125` (ECANCELED) after `error_ms=992`; the driver
  cancelled the stalled job (Pi 4 rerun: 963 ms).
- The reset counters are `resets=na` in every probe line: this kernel has none,
  so the probe cannot count resets and the kernel log is the only evidence.

### GPU resets (the reset-pair question)

`dmesg-diff.txt`, complete:

```
[132243.259093] v3d fec00000.v3d: [drm:v3d_reset [v3d]] *ERROR* Resetting GPU for hang.
[132243.259180] v3d fec00000.v3d: [drm:v3d_reset [v3d]] *ERROR* V3D_ERR_STAT: 0x00001000
[132252.987174] v3d fec00000.v3d: [drm:v3d_reset [v3d]] *ERROR* Resetting GPU for hang.
[132252.987229] v3d fec00000.v3d: [drm:v3d_reset [v3d]] *ERROR* V3D_ERR_STAT: 0x00001000
[132267.579349] v3d fec00000.v3d: [drm:v3d_reset [v3d]] *ERROR* Resetting GPU for hang.
[132267.579403] v3d fec00000.v3d: [drm:v3d_reset [v3d]] *ERROR* V3D_ERR_STAT: 0x00001000
```

The probe's reset counters: `reset_counter=na` and `resets=na` in all probe
lines (see above), so they give no count.

- **Observed 2026-12-20:** three reset pairs, gaps 9.728 s and 14.592 s. The
  kernel log grew by exactly these six lines over the session (716 lines before,
  722 after); no other kernel line was added.
- **Pi 4 comparison (observed 2026-12-19 on the rerun page):** three pairs at
  6350.2 s, 6360.1 s and 6374.8 s, gaps about 9.9 s and 14.7 s, which that page
  left unexplained ("a third appears here and this page does not explain it").
  The first Pi 4 run never got far enough to compare. So **yes, the extra pair
  shows up here too**, with the same spacing.
- **Which step caused each (inferred, from timestamps).** The harness trace
  uses `CLOCK_MONOTONIC` (`fences-trace.txt` header `clock=monotonic_ns`); the
  kernel log uses its own clock, which on this board runs ahead of it by about
  1.54 s after 36 h of uptime (inferred: CLOCK_MONOTONIC equalled
  CLOCK_BOOTTIME right after the run, so no suspend gap; the offset is taken
  from the two F3a matches below, which agree to within 0.01 s).
  - F3a of the 5000 ms run: the errored fence is taken between F2 rep 20
    (`t_ns=132250365066439`) and `fence-error-a` (`t_ns=132251448879585`),
    about 1.08 s, the stall-and-cancel time. Kernel log reset at 132252.987,
    i.e. about 1.54 s after `fence-error-a`.
  - F3a of the 12000 ms hold-limit run: between its F2 rep 20
    (`t_ns=132264964903891`) and its `fence-error-a`
    (`t_ns=132266040790150`). Kernel log reset at 132267.579, again about
    1.54 s after `fence-error-a`. The hold-limit run BLOCKs only fence-hold and
    fence-timeout; it still runs F2, F3a and F3b (`fences-hold12000.txt`:
    `SUMMARY passed=3 failed=0 blocked=2`), so its F3a stalls a job and resets
    the GPU like the first one.
  - The first reset at 132243.259 maps to about 132241.72 on the monotonic
    clock, before the 5000 ms `fences` run started (trace `t0=132242079165925`)
    and so inside the probe, whose only stalling check is `stall-status`.
  - `implicit-sync` (which has no stall) added no reset.
- **Reading:** the "extra" reset pair is the hold-limit run's own F3a, not an
  unexplained GPU event. `v3d-board-run-README.md` step 5 says "F3a causes one
  more reset" but does not say that step 6 causes one as well (harness/README
  finding 1 below). The same arithmetic on the Pi 4 rerun's spacing fits the
  same three causes (inferred; that page's raw trace was not re-analysed here).
  None of the resets caused a failure, and the display state afterwards was
  unchanged (see "Cleanup").

### VERDICT lines, `fences --fence-source v3d --hold-ms 5000`

From `fences.txt` (exit 0). The harness was DRM master on `/dev/dri/card0`
(`vc4`):

```
VERDICT fence-hold PASS no latch for 5000 ms, frame A kept on its planes
VERDICT fence-signal PASS presented after signal n=20 median_ms=13.4 max_ms=13.9 violations=0
VERDICT fence-error PASS errored fence (errno 125): frame B dropped, frame A kept on its planes
VERDICT fence-badfd PASS refused before commit, frame A stayed: negative=errno 22; closed=errno 22; not-sync-file=errno 22
VERDICT fence-timeout PASS below L=2500ms: timeout_reported=yes latched_after_signal=yes second_timeout=no; above L=10000ms: timeout_reported=no latched_after_signal=yes second_timeout=no
SUMMARY passed=5 failed=0 blocked=0
```

- **F1 fence-hold PASS.** A v3d job fence held frame B unsignalled for 5000 ms
  and vc4 latched nothing (`b_latched_in_hold=false a_released_in_hold=false`);
  B was presented after the signal.
- **F2 fence-signal PASS.** 20 samples, every one `early=false`,
  `flip_from=vblank`, `order=ok`; signal to presented 5.0 ms minimum, 13.4 ms
  median, 13.9 ms maximum. This is the first F2 judged on a BCM2711 board with
  the fixed judge (`2048e55a`) on a live run; the Pi 4 F2 was re-judged from its
  committed traces only (Pi 4 rerun page, "F2 re-judged").
- **F3a fence-error PASS.** The errored fence (`errno=125`,
  `sync_file_status=-125`) made vc4 drop frame B (`b_dropped=true`) and keep
  frame A (`a_released=false`).
- **F3b fence-badfd PASS.** A negative fd, a closed fd and a fd that is not a
  sync_file were refused with `EINVAL` before the commit, and frame A stayed
  (`a_stayed=true b_usable=yes`), as on the 2026-12-12 page.
- **F4 fence-timeout PASS.** With a 2500 ms latch timeout the timeout was
  reported and B latched after the signal; with 10000 ms it was not reported
  and B latched after the signal. No second timeout in either rep.

`fence-order.txt`: `FENCE-ORDER total=23 violations=0`, `ok` for every rep.

### Hold-limit run, `--hold-ms 12000`

`fences-hold12000.txt` (exit 3): `fence-hold` and `fence-timeout` are BLOCKED
with `fence source v3d cannot hold 12000 ms (the hold chain of a v3d job runs
out and the job ends by itself (a signal, not an error) after 12000 ms; holds up
to 10000 ms)`, the design's BLOCKED naming the 10000 ms v3d hold limit.
`fence-signal` PASS (`n=20 median_ms=13.4 max_ms=13.8 violations=0`),
`fence-error` and `fence-badfd` PASS. `SUMMARY passed=3 failed=0 blocked=2`.

### VERDICT lines, `implicit --fence-source v3d --hold-ms 5000`

From `implicit-sync.txt` (exit 0):

```
VERDICT implicit-hold PASS no latch for 5000 ms with an unsignalled implicit write fence, frame A kept on its planes; B latched 10.854 ms after the signal
VERDICT implicit-override PASS frame B latched 16.808 ms after the commit with a signalled IN_FENCE_FD while the implicit write fence was unsignalled: the explicit fence overrides it
SUMMARY passed=2 failed=0 blocked=0
```

On 2026-12-12 these were BLOCKED on this board for lack of a fence source
(`implicit-sync-reterminal-2026-12-12.md`).

### Summary

`summary.txt` (`scripts/v3d-run-summary.py`, exit 0) ends with:

```
V3D_RUN_VERDICT PASS v3d source, 8 probe checks and 7 scenarios PASS
```

## Comparison with the Pi 4 (same SoC family)

| Item | reTerminal, observed 2026-12-20 | Pi 4 rerun, observed 2026-12-19 |
| --- | --- | --- |
| Kernel | `6.12.47+rpt-rpi-v8` | `6.12.62+rpt-rpi-v8` |
| vc4 card / v3d card | `card0` / `card1` | `card1` / `card0` |
| Output driven | HDMI-A-1 1920x1080 (DSI-1 connected, not selected) | HDMI-A-1 1080x1080 |
| Probe | 8 of 8 PASS | 8 of 8 PASS |
| F1, F3a, F3b, F4, implicit | PASS | PASS |
| F2 | PASS, `violations=0` (fixed judge, live run) | FAIL 17 of 20 under the old judge; 0 of 20 when re-judged from the traces |
| Reset pairs in the session | 3 (probe, F3a, hold-limit F3a; inferred) | 3 (third left unexplained on that page) |
| `V3D_RUN_VERDICT` | PASS | FAIL (F2, old judge) |

## Reading (inferred)

- **Q2-type question (does vc4 honour a real GPU producer in-fence):** on this
  board yes, from the log: F1 latched nothing for 5000 ms while the v3d fence
  was unsignalled, F3a dropped the frame on an errored fence, and implicit-hold
  held on the unsignalled implicit write fence. The fenced commits are page
  flips after the first (modeset) commit of the output, and the backend issues
  those with `NONBLOCK | PAGE_FLIP_EVENT`; only a modeset commit blocks (read
  from source: `crates/composition-drm/src/lib.rs` at the built commit, the
  `flags` choice in the commit path). So the in-fence vc4 honoured here was on
  a NONBLOCK commit (inferred from that source reading together with the log;
  the flags were not traced on the board, not measured).
- **Q4-type question (flip time against the fence signal, latch timeout against
  the readiness wait):** every F2 flip came after the fence signal (5.0 to
  13.9 ms later, `early=false` in all 20), and F4 shows the harness's latch
  timeout reported at 2500 ms but not at 10000 ms with a 5000 ms hold, with B
  latching after the signal in both reps.
- Nothing here says anything about the screen: it was not observed.

## Harness findings (reported, not fixed here)

1. **`v3d-board-run-README.md` under-counts the resets.** Step 5 says F3a
   causes one more reset, but step 6 (the hold-limit run) also runs F3a and
   causes a third. The design's "two resets" expectation therefore does not
   match what the script does; the run itself is correct. Evidence:
   `dmesg-diff.txt`, `fences-hold12000.txt`, the timing in "GPU resets".
   The fix would be in the README (or in skipping F3a in step 6), not in the
   source.
2. **The README of `check-fence-board-page.sh` names only boards `rpi5` and
   `rpi4`** for v3d producer-run pages; the script's glob accepts any board
   name, and this page is checked by it. Documentation only.

## Cleanup

Observed 2026-12-20 after the session, over ssh:

- The scratch directory under `/tmp` was removed (`ls` on it: no such file or
  directory); `/tmp` holds the same entries as before the session.
- `pgrep` found no `drm-harness` process.
- `uname -r`: `6.12.47+rpt-rpi-v8`; `uptime`: up 1 day 12:45 (no reboot).
- `display-guard.sh detect` printed nothing (exit 0): no display unit active,
  as before the session. Boot target `multi-user.target`, `getty@tty1.service`
  `active`, the Slint launcher unit `inactive` and `disabled` as found.
- vc4 DRM state (debugfs, read only) as before: DSI-1 on `pixelvalve-1` and
  HDMI-A-1 on `pixelvalve-2`, both `enable=1 active=1`, planes 79 and 91 back on
  the same fbcon framebuffer as before the run. Sysfs connector status is
  unchanged except `Writeback-1`, which read `unknown` before and `connected`
  after (a writeback connector; why its status changed is not measured,
  probably the harness's connector probe, inferred; it is `disabled` and bound
  to no CRTC).
- The screen itself was not observed: kvm-reterminal is away and no frame was
  captured.
