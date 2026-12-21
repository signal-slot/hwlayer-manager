# Implicit-sync board run on the reTerminal (CM4, BCM2711, vc4), observed 2026-12-12

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

One `drm-harness implicit` session (scenarios `implicit-hold` and
`implicit-override`, from [`implicit-sync.md`](implicit-sync.md)) on the Seeed
reTerminal (Raspberry Pi Compute Module 4, BCM2711, vc4), plan #424 item
`board-reterminal`. All results are observed 2026-12-12 (board `date -u`
18:22Z) unless tagged otherwise. This is portability evidence only: it never
counts toward M1, M2 or M3.

**Short result.** Both scenarios are BLOCKED `no fence source`. They need a
`sw_sync` timeline to put an unsignalled write fence on the exported dma-buf;
this kernel (`6.12.47+rpt-rpi-v8`) has none (`# CONFIG_SW_SYNC is not set`, no
`sync/` directory under the mounted debugfs). That is a real result: nothing
about vc4's treatment of a `dma_resv` write fence at commit was observed on
this board, so the "board run pending" for vc4 stays open. The screen was
not observed.

Evidence directory: `implicit-sync-reterminal-2026-12-12/`.
The out-fence run with the kernel timestamp has its own page,
[`out-fence-reterminal-2026-12-12.md`](out-fence-reterminal-2026-12-12.md).

| File | What |
| --- | --- |
| `source-facts.txt` | read-only board and fence-source facts |
| `fence-caps.txt` | `fence-caps --device /dev/dri/card0`, exit 0 |
| `harness-run.txt` | the `implicit` run under `display-guard.sh run`, exit code, on-board `trace-check` |
| `trace.log` | the `--trace` file (header line only) |
| `after-run.txt` | display-guard restore lines, `/tmp` after, unit and connector states, `dmesg` tail |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls -la /tmp` before the copy and after removing the work directory |

## Build and board

- Commit `4dde8034298a58322b34a752120b02d7ef7bd9cb`; `drm-harness` static
  `aarch64-unknown-linux-musl`, 1880776 bytes, sha256
  `6375043a6294c5eeba8801dd7be6afc6a810e81b0416289ac626ebb62497ad93`.
- Raspberry Pi Compute Module 4 Rev 1.0, kernel `6.12.47+rpt-rpi-v8`, card0
  `vc4-drm`, output `HDMI-A-1` (CRTC 102, 1920x1080, 60 Hz, observed 2026-12-12), planes 91 and
  127 would have been used. `fence-caps` (exit 0): all 60 planes `IN_FENCE_FD
  yes`, CRTCs 59, 78, 90, 102, 114, 126 `OUT_FENCE_PTR yes`.
- User: the ordinary lease user, no sudo for the harness.

## Fence source

```
FENCE-SOURCE none reason=node-missing
```

debugfs is mounted at `/sys/kernel/debug`; `/sys/kernel/debug/sync/sw_sync`
and the `sync/` directory are absent (also with `sudo -n`); `/boot/config-*`:
`CONFIG_SYNC_FILE=y`, `# CONFIG_SW_SYNC is not set`, `CONFIG_DEBUG_FS=y`.
Nothing was mounted or loaded. If a `sw_sync` timeline existed, a PASS here
would be a `sw_sync` timeline that is not a producer; no PASS occurred.

## Command

```
sh ./display-guard.sh run --drm-master <dir>/g3.state -- \
  ./drm-harness --device /dev/dri/card0 --connector HDMI-A-1 --profile generic \
  --trace <dir>/itrace.log --hold-ms 5000 implicit
```

Exit 3 (none failed, some BLOCKED).

## Verdicts

```
VERDICT implicit-hold BLOCKED no fence source
VERDICT implicit-override BLOCKED no fence source
SUMMARY passed=0 failed=0 blocked=2
```

Harness: `trace lines=1 failed=0`; the trace has only its header and
`trace-check` counts are all 0 (exit 0): nothing was committed.

## Expectation

[`implicit-sync-prepare-fb-source.md`](implicit-sync-prepare-fb-source.md)
(read from source, not this board's kernel) is the place for what vc4 is
expected to do; this run could not test it. Nothing is claimed here about
either scenario.

## Screen and console

Screen not observed: the KVM's MCP server failed to connect (`502`, "Error
POSTing to endpoint ... NanoKVM <kvm-host> request failed ... Connection
refused"; host name written `<kvm-host>`). The serial console was not needed;
`dmesg` over ssh after the runs ends in boot-time lines only (`after-run.txt`).

## Leaving the board as found

- display-guard `detect`, `stop` and `restore` printed `DISPLAY-GUARD none`,
  exit 0: no display unit was active (display-manager, lightdm, gdm, sddm,
  greetd, weston, slint-launcher `inactive`; the tty1 getty `active` before
  and after). Nothing was stopped, so nothing had to be restored.
- Connectors after: `DSI-1` connected, `HDMI-A-1` connected, `HDMI-A-2`
  disconnected, `Writeback-1` connected (read `unknown` before the runs).
- `/tmp` before and after differ only in `/tmp`'s own modification time.
- Nothing mounted, no module loaded, board not rebooted.

## What this does not show

Not measured: a write fence on a vc4 dma-buf holding a commit; an explicit
fence overriding it; a producer fence; the picture on screen.
