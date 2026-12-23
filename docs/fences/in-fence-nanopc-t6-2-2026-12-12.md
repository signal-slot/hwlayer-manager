# In-fence board run on NanoPC-T6-2 (RK3588, VOP2), observed 2026-12-12

One `drm-harness fences` session (scenarios F1 to F4 of
[`imx95-board-check-design.md`](imx95-board-check-design.md) §4) on the second
NanoPC-T6 (RK3588, VOP2), plan #413 item `board-nanopc-t6-2`. All results
below are observed 2026-12-12 (host UTC, about 01:17Z) unless tagged
otherwise. This is portability evidence only: it never counts toward M1, M2
or M3.

**Short result.** No fence was taken. The kernel has no `sw_sync`
(`CONFIG_SW_SYNC` is not set), so F1, F2, F3a and F4 are BLOCKED
`no fence source`, the valid outcome of the source rule. F3b (bad
descriptor), which needs no fence source, FAILED before any request because
both HDMI connectors of this board were disconnected (`no connected
output`). The KVM shows the other NanoPC-T6, not this board, so the screen was
not observed.

Evidence directory: `3ec4792b:docs/fences/in-fence-nanopc-t6-2-2026-12-12/` (the run's files were removed from the repository on 2026-12-21; only [`fence-caps.txt`](in-fence-nanopc-t6-2-2026-12-12/fence-caps.txt) is still here).

| File | What |
| --- | --- |
| `source-facts.txt` | read-only fence-source facts (step 3) |
| `fence-caps.txt` | `drm-harness fence-caps` output and exit code |
| `harness.log` | the `fences` run (with the display-guard lines) |
| `run-output.txt` | the ssh output of the run: display-guard exit code and the log |
| `trace.log` | the `--trace` file (header only) |
| `check-fence-order.txt` | `scripts/check-fence-order.sh harness.log trace.log` output and exit code |

## Build and board

- Commit: `5ebeee4de11de14af290f16eecd10d814fa1ebee` (tip of `main`),
  built with `scripts/cross-aarch64.sh --locked -p composition-drm-harness
  --bin drm-harness` (aarch64 musl, static).
- Kernel: `6.18.65-current-rockchip64` (Armbian). Note: the
  earlier RK3588 pages (up to 2026-12-08) name `6.18.55` for the first NanoPC-T6; this
  board runs a later package.
- Card: `/dev/dri/card0`, driver `rockchip` (`card1` is `panthor`, the GPU).
- Connectors: `HDMI-A-1` disconnected, `HDMI-A-2` disconnected (sysfs
  `status`). No connector and CRTC were selected, since none is connected.
- CRTCs 81 and 82, both `OUT_FENCE_PTR yes`.
- Planes 33, 39, 45, 51, 57, 63, 69, 75, all `IN_FENCE_FD yes` (`fence-caps`,
  exit 0). This matches the earlier recorded probes of
  [`property-presence.md`](property-presence.md).
- No display unit was active: `display-guard.sh detect` printed nothing, and
  the run printed `DISPLAY-GUARD none` before and after.

## Fence source

Read-only facts (`source-facts.txt`): debugfs already mounted at
`/sys/kernel/debug`; `/sys/kernel/debug/sync/sw_sync` absent (checked as
root); `/proc/config.gz` and `/boot/config-6.18.65-current-rockchip64` both
say `CONFIG_SYNC_FILE=y` and `# CONFIG_SW_SYNC is not set`. Nothing was
mounted, no module was loaded, nothing in kernel, DRM, udev or seat
configuration was changed. This agrees with the source reading in
[`in-fence-board-sources.md`](in-fence-board-sources.md) Q1 for the Armbian
config (read from source there, observed here).

The harness line:

```
FENCE-SOURCE none reason=node-missing
FENCE-WRITEBACK absent (not used)
```

## Command

On the board, in one `mktemp -d` work directory under `/tmp`, as root:

```
sh ./display-guard.sh run --drm-master <dir>/guard.state -- \
  ./drm-harness --profile generic --trace <dir>/trace.log --hold-ms 10000 fences
```

`display-guard.sh` exit 1 (the harness's exit status: one FAIL).

## Verdicts

Every VERDICT and SUMMARY line, verbatim from `harness.log`:

```
VERDICT fence-hold BLOCKED no fence source
VERDICT fence-signal BLOCKED no fence source
VERDICT fence-error BLOCKED no fence source
VERDICT fence-badfd FAIL no connected output
VERDICT fence-timeout BLOCKED no fence source
SUMMARY passed=0 failed=1 blocked=4
```

Before F3b the log has
`session scenario=fences source=master device=/dev/dri/card0 driver=rockchip master=yes profile=generic producers=local`
and `error scenario=fence-badfd message="no connected output"`: the harness
became DRM master but found no connected output, so no frame A was shown and
no bad-descriptor request was made.

- **F2 latency:** none, F2 was BLOCKED (no `fence_signal` records, no
  `FENCE-SIGNAL` lines).
- **F4 fields:** none, F4 was BLOCKED (no `fence_timeout` records).
- **Trace:** `trace.log` holds only the `hdr` line; `drm-harness trace-check`
  on the board: `TRACE lines 1`, `TRACE hdr 1`, every other count 0, exit 0.
- **check-fence-order** (host): `FENCE-ORDER malformed ...trace.log:0: no
  FENCE-SIGNAL line`, `FENCE-ORDER total=0 violations=0`, exit 1. Expected
  with no fence source: no signal was ever made, so there is no order to
  check. It is not an order violation.

## §7 cause for each FAIL

- `fence-badfd` FAIL: none of the §7 causes (they cover F1 and F3a, and no
  request reached the kernel). The log names the cause: no connected output,
  both HDMI connectors disconnected (sysfs and the harness agree). This is a
  setup gap of this board, not a finding about VOP2's handling of
  `IN_FENCE_FD`. Whether a monitor or dummy plug was ever attached to this
  board is unknown.

## Pictures

Not observed. The leased NanoKVM captures the HDMI output of the other
NanoPC-T6 (the lease says so, and its screen showed that board's text console
with a different host name at 01:17Z), and both HDMI connectors of this
board were disconnected. No frame of this board could be on it, so no
picture was taken for F1 or F2 and no picture is stored. One control
screenshot of the KVM was taken to check this; it is not stored because it
shows another board's console with device identifiers.

Picture verdicts: F1 start, F1 end, F2 after signal: not observed (no
pictures; the scenarios were also BLOCKED).

## Leaving the board as found

- `display-guard.sh`: `DISPLAY-GUARD none` (no unit was stopped, so none had
  to be restored). `getty@tty1.service` was still `active` after the run.
- `/tmp`: listed before the copy and after removing the work directory; the
  two listings (three entries) are identical.
- No file was left outside `/tmp`, nothing mounted, no module loaded.

## What would make this board take a fence

Both points are for the planner, not done here: a kernel with
`CONFIG_SW_SYNC=y` (or another fence source the harness can drive), and a
sink on an HDMI connector (monitor, dummy plug, or the KVM moved to this
board) so that F3b and the pictures can run.
