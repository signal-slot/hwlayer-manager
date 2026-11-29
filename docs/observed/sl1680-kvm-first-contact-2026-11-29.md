# SL1680 (Luna): KVM first contact, observe-only, 2026-11-29

**Scope.** SL1680 (Synaptics) is a candidate that SoW §5.4 does not list. This page counts toward **none of M1-M3**. In particular
it is not evidence for **M1** and not for **M3**. It is the first observation of the farm's Luna board through its NanoKVM
(HDMI capture plus keyboard input). There is no ssh, serial or power resource for this board.

Observe-only: nothing was typed, clicked or changed on the board. No package, flash, boot, display, udev, seat or service change, no reboot, no login.

## Earlier attempts

Three earlier agent sessions for this page on 2026-11-29 never reached their first turn: two with this KVM leased, one host-only.
Times omitted. Cause: not known. This is the fourth session; it did reach its first turn.

## Connection

- The KVM MCP server connected; the screenshot, key-press, mouse and type-text tools were registered (observed (2026-11-29, KVM)).
- The first screenshot call returned within seconds, no retry needed (observed (2026-11-29, KVM)).
- Earlier registration note says the first three attempts after the unit joined returned `failed to capture screenshot`; none of that occurred here (observed (2026-11-29, KVM)).

## What the board shows

Three screenshots in a row, last one used (stale-frame rule of `docs/kvm-capture-compare.md`).

| Item | Value |
|---|---|
| Capture size | 1920x1080 JPEG, about 200-235 KB per frame (observed (2026-11-29, KVM)) |
| State | A running full-screen application, not a boot screen, login screen, desktop with panel, or console (observed (2026-11-29, KVM)) |
| Content | A shaded-relief map (Mapbox attribution, GSI attribution) with a cream info card at top right, Japanese text. Card says the area is analysed; 214 tiles analysed, 132 without DEM, 0 out of range; per-tile average read 27 + preprocess 100 + NPU 157 + postprocess 0.1 ms; "Inference: SyNAP (SL1680 NPU), screen 60 fps"; 15 orange dots mark AI-flagged terrain, purple rings mark known tumuli (observed (2026-11-29, KVM)) |
| Mouse | A pointer arrow visible at the top-left corner (observed (2026-11-29, KVM)) |
| Animation | The map moved between screenshots 1, 2 and 3 (zoom/pan, different dots visible), so the picture is live, not frozen (observed (2026-11-29, KVM)). Frames 1 and 2 differed from 3, as the stale-frame warning predicts or the map just animated; which, not known |
| Identifiers | No host name, address, MAC, serial number or credential visible (observed (2026-11-29, KVM)) |
| Meaning | The board runs a demo application that claims to use the SyNAP NPU; this is the application's own text, not a measurement (inferred) |
| Link up at 1920x1080 | HDMI output is active at 1920x1080 (inferred from the capture size) |

## Console and commands

No text console or terminal was visible, and no logged-in shell was reachable with the keyboard alone: the application fills the screen.
Sending keys could have changed the application's state or switched VT, and the contract allows only an already open terminal. So no key was sent.

| Command | Result |
|---|---|
| `uname -a` | not run: no terminal |
| `cat /etc/os-release` | not run: no terminal |
| `ls -l /sys/class/drm` | not run: no terminal |
| `dmesg \| grep -i drm` | not run: no terminal |
| `modetest -p` | not run: no terminal |

## camera-check

- `python3 scripts/camera-check.py --self-test` printed `31 checks` and `PASS` (observed (2026-11-29, host)).
- The frame check `--rotation 0 --panel full` was **not run**. The final frame has no flat-colour area worth an expectation (a map and text; the cream card only partly), and the frame file lived in the harness's tool-result store, which this session could not copy into the workspace (permission refused). So no frame is committed either; the frame is described above.

## Open questions this session could not answer

1. Kernel, distribution, DRM driver and its planes/formats: no shell.
2. Which application is on screen, how it starts, and which compositor or direct-DRM path it uses.
3. Whether a console or VT can be reached by keyboard without disturbing the application.
4. Whether the 60 fps in the card is the real scanout rate.
5. EDID mode list as seen by the board (the sink is the NanoKVM).
6. Whether ssh or serial can be added to the farm for this board.
