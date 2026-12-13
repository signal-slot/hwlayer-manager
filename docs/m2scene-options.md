# m2scene: command-line options, exit codes and output lines

Date: 2026-11-29. Evidence tag: read from source (no device was run for this page).

This page is a reference for the non-milestone board-metrics sessions (SoW §10
figures, `docs/open-issues.md` X-04). It says nothing about M1, M2 or M3.

Source read (read from source): `crates/composition-drm/examples/m2scene.rs` at
commit `d0eab389cacad5f53e9c76541d862ec6df307464`. Line numbers below are of
that file at that commit.

## Build

Read from the README of the script (`scripts/cross-aarch64-README.md`): the
script cross-builds for `aarch64-unknown-linux-musl` (static, linked with the
toolchain's `rust-lld`) and exits non-zero unless every executable it built is
`ARM aarch64`. It passes any cargo arguments through; executable paths go to
stdout, progress to stderr.

```sh
scripts/cross-aarch64.sh --locked -p composition-drm --example m2scene
```

The README lists the no-argument recipe (probe and drm-harness) and CI's
explicit lines; `--example m2scene` follows its "any cargo build args" form
and is not one of the lines it lists. Host run form from the source doc
comment (lines 4-5): `cargo run -p composition-drm --example m2scene -- [options]`.

## Options

Read from source: lines 4-17 (doc comment), 95-96 (`USAGE`), 109-156
(`Options`, `parse_args`). Options take their value as the next argument
(`--opt VALUE`; no `--opt=VALUE` form). Arguments are parsed left to right, a
later repeat overrides an earlier one.

| Option | Default | Meaning |
|---|---|---|
| `--device PATH` | `/dev/dri/card0` | DRM device node to open. |
| `--frames N` | `300` | Number of frames to commit (`u32`, decimal). |
| `--output N` | `0` | Index into the backend's reported outputs (`caps.outputs`), not a connector id or name. Selects the output whose mode is used. |
| `--profile P` | `generic` | `generic` (`DriverProfile::Generic`) or `imx95` (`DriverProfile::Imx95Dpu`). Any other value is a usage error. |
| `--plane-alpha A` | `0x8000` | Plane alpha of layer `top`, decimal or `0x`-prefixed hex, `u16`. `0x8000` is the scene; any other value is a variant and the `RUN` line gets ` alpha=0x<4 hex digits>` (lines 969-979). Meant for drivers without plane alpha, which refuse the scene with `plan.no_plane ... reasons=0x10` (lines 11-14). |
| `--dry-run` | off | Opens no device; prints the RUN line, the scene and the plan on a modelled i.MX95-DPU-like topology at the docs' 1280x800, then exits (lines 655-697). Not a hardware result. |
| `-h`, `--help` | | Prints `USAGE` to stderr, exits 2. |

Notes (read from source):

- There is no connector option; the output is chosen only by `--output`.
- A decimal `--plane-alpha` is parsed with `number`; a bad hex or decimal gives
  `bad number <text>` (lines 141-149, 158-160).
- `--frames 0` is accepted by the parser; the loop then does not run and
  `committed` stays 0, so no blank frame is committed (lines 874, 907).
- What the `--plane-alpha` variant changes is left to
  `docs/m2scene-plane-alpha-variant.md` (a separate page, not yet present at
  the commit above; link it once it lands).

## Exit codes

Read from source: lines 78-79, 783-786 (`fail`), 952-962 (`main`), 800, 805-810,
816-825, 944-949, 688-695.

| Code | Trigger |
|---|---|
| 0 | `VERDICT m2scene: DONE` (device run with no errors) or `DONE dry run`. |
| 1 | A run that failed: dumb-buffer creation, register, draw or finish error; `validate` or `commit` error at some frame (`frame N: <code>`); a submission not latched within the 1 s wait (`LATCH_WAIT`, line 105); device lost; a blank-frame wait failing. Also the dry run when the modelled topology refuses the scene. The `RESULT` line is still printed first for device runs. |
| 2 | Usage error (unknown argument, missing value, bad number, unknown profile, `-h`); `cannot open <device>`; DRM master unavailable (`acquire_master_lock` failed: another process holds it, and the example never stops other processes); no output with the index given by `--output`. |

Exit 2 for usage errors prints only to stderr (message, then `USAGE`) and no
`# date:` line. Exit 2 for device problems prints `VERDICT m2scene: FAIL
<reason>` on stdout after the `# date:`, `RUN`, `DEVICE` and `KERNEL` lines;
the `RESULT` line is not printed in those cases.

## Lines printed

Read from source: lines 48-75 (output doc comment), 245-262, 655-697, 779,
788-950, 965-979. All on stdout unless noted.

| Line | When | Content |
|---|---|---|
| `# date: YYYY-MM-DD` | First, after argument parsing (UTC system clock) | The date line `scripts/trace-to-metrics.py` needs. |
| `# not a hardware result: host dry run` | `--dry-run` only | |
| `RUN date=... side=linux stage=B tool=m2scene-<version> time=<ISO 8601 UTC> frames=N mode=device\|dry-run [alpha=0xNNNN]` | After the date line | `alpha=` only when `--plane-alpha` differs from `0x8000`. |
| `DEVICE <path>` | Device run (`(not opened)` suffix in a dry run) | |
| `KERNEL <osrelease>` | Device run | From `/proc/sys/kernel/osrelease`, `unknown` if unreadable. |
| `DRIVER <name> profile <Profile>` | Device run, after the device opened | Driver name from the backend. |
| `MODE 1280x800@60.000Hz output 0 (crtc 31)` (literal example) | Device run, after master and output lookup | Fields: `{width}x{height}@{refresh}Hz`, refresh printed as whole Hz, a dot and three digits of the milli-Hz remainder; then the output index and the CRTC id. Source (read from source): `m2scene.rs:828`. |
| `SCENE layer=base\|top buffer=a,b format=AR24 src=... dst=... zorder=Z blend=premultiplied alpha=0xAAAA` | Two lines, before the trace header | `top` carries the `--plane-alpha` value. |
| `CETRACE v=1 ev=hdr ...` | Before the first frame | Header; `clock=monotonic_ns`, or `rel_ns` if the monotonic base cannot be read. |
| `CETRACE v=1 ev=validate\|commit\|latched\|released ...` | Per frame | Also `dropped`, `latch_timeout`, `device_lost`, `caps_changed` events when they occur (lines 492-575). |
| `CLEANUP K buffer(s) still on screen, ...` | If buffers are still submitted or scanning at the end | |
| `NOTE ...` | Dry run banner; or when the final blank frame is refused (line 922) | |
| `RESULT frames=N committed=C latched=L dropped=D timeouts=T [device_lost=1]` | End of a device run, also on exit 1 | `committed` counts every successful commit including the final empty frame, so a 300-frame run can show 301. `latched`, `dropped` and `timeouts` count the matching trace events. |
| `PLAN` / `PLANNED` | Dry run only | The plan on the modelled topology. |
| `VERDICT m2scene: DONE\|FAIL <reason>` | Last line | Matches the exit code (0 / 1 or 2). |

The `CETRACE` line format (fields, units, `t` and `at` as `CLOCK_MONOTONIC`
nanoseconds, `tev` and `vseq` on `latched`, `dur` on `validate` and `commit`)
is defined in `docs/trace-format.md`; this page does not restate it.

## Per-frame behaviour (read from source)

Lines 39-46 and 874-903: for each frame, `validate`, a non-blocking `commit`
(the backend uses `NONBLOCK | PAGE_FLIP_EVENT`, per the doc comment), then a
wait for that submission's page-flip event, up to 1 s, before the next frame.
Frames alternate between two buffer slots. After the loop, one empty frame is
committed so the last buffers come back (lines 906-929). The example
interprets none of the times itself (lines 77-78).

## What this page does not say

It reports no measured figure and no board result. Where the source and a
board's behaviour could differ (for example which driver accepts the scene),
only a session's observed page can say, with its own date.
