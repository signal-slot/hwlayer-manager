# NanoPC-T6 (second board): precompose fill and multi rows, A1-A6 with --precompose, 2026-12-26

**Non-milestone CPU blend run, not hardware composition.** These rows drive the
Rust engine's pre-composition (a CPU blend into a dumb buffer) through
`drm-harness`. A composed frame here would only show a CPU-flattened
framebuffer. It would never count as hardware composition or as evidence for M1, M2 or M3,
and this page makes no M1-M3 claim. In this session nothing was composed anyway:
**every row failed because the board had no connected display output**.

Plan #497, item board-nanopc-t6-2 (optional board). Context:
[docs/precomposition-design.md](../precomposition-design.md) §10,
[docs/precomposition-q10-stopped-producer.md](../precomposition-q10-stopped-producer.md),
[docs/precomposition-q10-multi.md](../precomposition-q10-multi.md),
[docs/board-scenarios.md](../board-scenarios.md) §6.

## Setup

| What | Value | Status |
|---|---|---|
| Commit | `972078481e5a` (main: "ffi: ce_fill_buffer"), which already holds the Fill trace event and the `--max-compositions` / `--precompose-fill` opt-ins of `board-scenarios.sh` | observed |
| Board | FriendlyElec NanoPC-T6 LTS (RK3588), Armbian trixie, kernel `6.18.65-current-rockchip64` | observed 2026-12-26 |
| Build | In the task machine: `scripts/cross-aarch64.sh` (target `aarch64-unknown-linux-musl`). `file` reported: ELF 64-bit LSB executable, ARM aarch64, statically linked. The plain `cargo build -p composition-drm-harness --release --target aarch64-unknown-linux-musl` failed to link with the host `ld` (`unrecognized option '--fix-cortex-a53-843419'`). `cross-aarch64.sh` builds with the right linker | observed |
| Copied to the board (under `/tmp`, removed afterwards) | `drm-harness`, `scripts/board-scenarios.sh`, `scripts/linux-board-preflight.sh`, `scripts/display-guard.sh` | observed |
| DRM device | `card0` = `rockchip-drm` (`HDMI-A-1`, `HDMI-A-2`), `card1` = `panthor` (render only) | observed 2026-12-26 |
| Connectors | `card0-HDMI-A-1` **disconnected**, `card0-HDMI-A-2` **disconnected**. Nothing is attached to either HDMI port of this board. No console, KVM or power control is registered for it, so it could not be checked or changed from the farm | observed 2026-12-26 |
| Display client | none: `display-guard.sh detect` reported `display_unit=none`, so nothing was stopped and nothing had to be restored | observed |
| Picture | none (no sink, no KVM) | not observed |

## Preflight

`sh /tmp/linux-board-preflight.sh --harness /tmp/drm-harness`:

```
preflight: cards=card0,card1
preflight: connector.card0-HDMI-A-1=disconnected modes=0
preflight: connector.card0-HDMI-A-2=disconnected modes=0
preflight: connected_connectors=0
preflight: display_unit=none
preflight: harness=ok scenarios=modeset,recovery
preflight: tmp_free_kb=8089372
preflight: VERDICT=blocked reason=no-connected-connector
```

The preflight said `blocked`. The four runs still went ahead, to record how the runner and
harness fail on a sink-less board. They are harmless there: the harness opens
`card0`, finds no connected output and exits without a commit.

## Commands

Each run used `--out /tmp/pc497-<run>`, with HARNESS = `/tmp/drm-harness`:

- (a) `sh board-scenarios.sh --precompose HARNESS`
- (b) `sh board-scenarios.sh --precompose --max-compositions 2 HARNESS`
- (c) `sh board-scenarios.sh --precompose --precompose-fill --fill-frames 120 --trace HARNESS`
- (d) `sh board-scenarios.sh --precompose --max-compositions 2 --precompose-fill --fill-frames 120 --trace HARNESS`

## Results

Row lines, all from 2026-12-26 17:26:53Z to 17:26:58Z (each row took 0-1 s):

| Run | A1 | A2 | A3 | A4 | A5 | A6 | FILL precompose-fill |
|---|---|---|---|---|---|---|---|
| (a) | FAIL | FAIL | FAIL | FAIL | FAIL | FAIL | not run |
| (b) | FAIL | FAIL | FAIL | FAIL | FAIL | FAIL | not run |
| (c) | FAIL | FAIL | FAIL | FAIL | FAIL | FAIL | FAIL |
| (d) | FAIL | FAIL | FAIL | FAIL | FAIL | FAIL | FAIL |

### Verdict lines

(a) and (c): the harness runs of the rows and of the fill run:

```
VERDICT two-planes FAIL no connected output; precompose: no composition, the frames fit the planes
VERDICT two-planes FAIL open /dev/dri/card0: no connected connector; precompose: no composition, the frames fit the planes
VERDICT rotate FAIL no connected output; precompose: no composition, the frames fit the planes
VERDICT revoke FAIL open /dev/dri/card0: no connected connector; precompose: no composition, the frames fit the planes
VERDICT modeset FAIL no connected output; precompose: no composition, the frames fit the planes
VERDICT recovery FAIL no connected output; precompose: no composition, the frames fit the planes
VERDICT precompose-fill FAIL no connected output; precompose: no composition, the frames fit the planes   (c only)
```

(b) and (d): the same lines, each ending in
`; max-compositions 2: no frame composed`, for example:

```
VERDICT two-planes FAIL no connected output; precompose: no composition, the frames fit the planes; max-compositions 2: no frame composed
VERDICT precompose-fill FAIL no connected output; precompose: no composition, the frames fit the planes; max-compositions 2: no frame composed   (d only)
```

### Evidence lines

```
precompose: composed=none                                  (a)-(d)
precompose: max-compositions=2 one=0 two=0                 (b), (d)
fill: frames=none fills=none composed= compositions=       (c), (d)
commits=0 latched=0                                        (FILL, c and d)
trace: compose=0 lines=1                                   (FILL, c and d)
```

In (c), `drm-harness trace-check` on `FILL/precompose-fill.trace` printed
`TRACE lines 1`, `TRACE hdr 1`, `TRACE compose 0` and `TRACE fill 0`, with every other count at 0.
The trace holds only its `hdr` line. No `ev=fill` line was written because
`fill_buffer` was never reached.

### Failures

Every row and both FILL runs failed for the same cause: the harness logged `error
scenario=<name> message="no connected output"`, or for revoke `open /dev/dri/card0: no
connected connector`, before its first commit. The other `failed:` lines in
`result.txt` follow from that one cause:

- `not composed (no `composed N` with N >= 1 in the VERDICT line)` (the §6.5 rule of `--precompose`)
- `exit status 1`
- FILL: `no step label=precompose-fill frames=N record`, `no commit record`,
  `trace: compose=0 but the harness's records say ` (the runner prints an empty
  count when the harness wrote no records)

So nothing is shown about pre-composition, the fill of a spare or two compositions per
frame on RK3588 VOP2. **This session is not an observation of the fill or multi rows.**
They are still owed on this board once a sink is attached to `HDMI-A-1` or
`HDMI-A-2`. The 2026-12-25 bench on the first NanoPC-T6 saw `HDMI-A-1` connected
([precompose-bench-nanopc-t6-2026-12-25.md](precompose-bench-nanopc-t6-2026-12-25.md)),
so that board, or this one with a sink, can take the runs.

## Clean-up

The binaries, the scripts and the `/tmp/pc497-*` result directories were removed from the
board. No unit was stopped or started. No module was loaded or unloaded, and the board was not rebooted.
