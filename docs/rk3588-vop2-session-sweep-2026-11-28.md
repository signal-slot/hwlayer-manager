# RK3588 VOP2: TEST_ONLY window sweep, 1 to 8 windows (Q4)

Answers `docs/rk3588-backend-design.md` §7 **Q4**: are eight simultaneous
windows possible on RK3588 VOP2? Measured with `kms_sweep combos`, TEST_ONLY
only; nothing was committed for real, no camera or KVM was used.

## Session

| Item | Value | Tag |
|---|---|---|
| Date and time | 2026-11-28 19:56 UTC (UTC, from the tool's DATE line) | observed 2026-11-28 |
| Kernel (`uname -r`) | `6.18.55-current-rockchip64` | observed 2026-11-28 |
| Driver | `rockchip` 1.0.0, `/dev/dri/card0` | observed 2026-11-28 |
| Mode | 1920x1080@60Hz on the first connected connector and its CRTC | observed 2026-11-28 |
| Display manager before | `display-manager`, `gdm`, `lightdm`, `sddm`: all `inactive`; `display-guard.sh stop` printed `DISPLAY-GUARD none` (nothing to stop) | observed 2026-11-28 |
| Display manager after | `display-guard.sh restore` printed `DISPLAY-GUARD none`; `systemctl is-active display-manager`: `inactive` (the same state as before; nothing was stopped, so nothing needed restarting — see the Follow-up board check for why this board has no display manager at all) | observed 2026-11-28 |
| Leftovers in `/tmp` before | none from earlier runs (only systemd private dirs and the `.X11-unix`-style sockets dirs) | observed 2026-11-28 |
| `/tmp` after | binary, guard copy, state file and outputs removed; listing shows only the systemd private dirs | observed 2026-11-28 |
| Tool | `kms_sweep combos --max N --sets 4`, built with `scripts/cross-aarch64.sh --locked -p composition-drm --example kms_sweep` at e3928bc | observed 2026-11-28 |
| Step wrapper | one invocation per count N = 1..8, each under `timeout 60` | observed 2026-11-28 |

`kms_sweep` has no "exactly k" option: `--max N` tries k = 1..N, so the
row for count N is the `k=N` lines of the `--max N` run. Each non-primary
set is a deterministic selection (`--sets 4` further subsets per k).

## Follow-up board check (2026-11-28 23:58 UTC, after the run)

An earlier run on this board was cancelled for exceeding its time box before
this one, so the board state was re-checked after the sweep: whether any
display unit was left stopped, and whether anything was left in `/tmp`.

| Item | Result | Tag |
|---|---|---|
| Display units | `systemctl is-active display-manager gdm gdm3 lightdm sddm weston greetd cage sway`: `inactive` nine times; `systemctl is-enabled display-manager gdm gdm3 lightdm sddm`: `not-found` four times; `systemctl get-default`: `graphical.target` | observed 2026-11-28 |
| Packages | `dpkg -l` lists no `lightdm`, `gdm3`, `sddm`, `weston` or `greetd` package (X client libraries only, e.g. `libx11-6`) | observed 2026-11-28 |
| Journal | `journalctl` from boot prints no line matching `gdm`, `lightdm`, `sddm`, `weston`, `greetd` or `display-manager`: no display unit ever started or stopped in the running system | observed 2026-11-28 |
| `/tmp` | lists only the boot-time `systemd-private-*` dirs and the `.X11-unix`-style socket dirs; no example binary, and no guard state file (`/tmp/dg.state` is absent) | observed 2026-11-28 |
| Kernel and uptime | `uname -r`: `6.18.55-current-rockchip64` (unchanged); uptime 4 days, so the board was not rebooted between runs | observed 2026-11-28 |

This board has no display manager installed, so `DISPLAY-GUARD none` is its
normal state: the guard stopped nothing and had nothing to restore, and the
cancelled earlier run cannot have left a stopped display manager (inferred
from the unit, package and journal facts above). The board is left as found.

## Planes used

Candidates on the CRTC are 7 planes (33, 45, 51, 57, 63, 69, 75), with 33 as
the primary (observed 2026-11-28). Plane 39 is a Primary-type plane with
`possible_on_crtc false` and is not a candidate. Planes 33, 45, 51 have 126
(format, modifier) pairs (Cluster-style lists); 57, 63, 69, 75 have 21
(Esmart-style lists). All have zpos 0..7. Every window is a full-screen
1920x1080 linear dumb buffer at scale 1:1 with distinct ascending zpos.

## Result per window count

| Windows | Run exit | Result | Sets tried / accepted | Tag |
|---|---|---|---|---|
| 1 | 0 | accepted | 33 / ok | observed 2026-11-28 |
| 2 | 0 | accepted | 5 of 5 sets ok (33+45, 51, 57, 63, 69) | observed 2026-11-28 |
| 3 | 0 | accepted | 5 of 5 ok (e.g. 33,45,51; 33,45,57; 33,57,75) | observed 2026-11-28 |
| 4 | 0 | accepted | 5 of 5 ok (e.g. 33,45,51,57; 33,51,69,75) | observed 2026-11-28 |
| 5 | 0 | **EINVAL** | 0 of 5 ok | observed 2026-11-28 |
| 6 | 0 | **EINVAL** | 0 of 5 ok | observed 2026-11-28 |
| 7 | 0 | **EINVAL** (all 7 candidates) | 0 of 1 ok | observed 2026-11-28 |
| 8 | 0 | **not testable**: the tool printed `NOTE --max 8 is more than the 7 usable planes`; the k=7 set was EINVAL | n/a | observed 2026-11-28 |

No step timed out or hung (every run exit 0, well inside 60 s).
`COMBO_MAX accepted_k` was 1, 2, 3, 4, 4, 4, 4, 4 for counts 1 to 8 (observed
2026-11-28).

## Quoted log

```text
=== COUNT 4
KERNEL 6.18.55-current-rockchip64
MODE 1920x1080@60Hz connector 84 crtc 81
CANDIDATES 33,45,51,57,63,69,75 primary 33
COMBO k=4 set=0 planes=33,45,51,57 scale=1.0000x1.0000 src=1920.0000x1080.0000 dst=1920x1080 result=ok
COMBO k=4 set=4 planes=33,51,69,75 scale=1.0000x1.0000 src=1920.0000x1080.0000 dst=1920x1080 result=ok
COMBO_MAX accepted_k=4
=== COUNT 5
COMBO k=5 set=0 planes=33,45,51,57,63 scale=1.0000x1.0000 src=1920.0000x1080.0000 dst=1920x1080 result=EINVAL
COMBO k=5 set=4 planes=33,51,57,63,75 scale=1.0000x1.0000 src=1920.0000x1080.0000 dst=1920x1080 result=EINVAL
COMBO_MAX accepted_k=4
=== COUNT 7
COMBO k=7 set=0 planes=33,45,51,57,63,69,75 scale=1.0000x1.0000 src=1920.0000x1080.0000 dst=1920x1080 result=EINVAL
=== COUNT 8
NOTE --max 8 is more than the 7 usable planes
COMBO_MAX accepted_k=4
VERDICT kms_sweep: DONE combos
```

## Q4 answer

- **Eight windows on one CRTC are not possible with this plane set**: only
  seven planes can scan out on the CRTC, so a count of 8 cannot be built
  (observed 2026-11-28, TEST_ONLY).
- **The kernel accepts at most four windows** (primary plus three) in every
  set tried; every set of five or more returned `EINVAL`, up to all seven
  (observed 2026-11-28, TEST_ONLY). This agrees with the earlier sweep in
  `docs/rk3588-vop2-session-2026-11-28.md`.
- The sets tried are a sample, not all subsets (`--sets 4` per k, so 5 sets
  per k from 2 to 4). Every sampled four-set passed, and every sampled
  set of five or more failed; a particular five-set that passes cannot be
  excluded from this sample, but 15 sampled sets all failed and k=7 (the
  only possible set) failed (inferred).
- The cause of the k=5 refusal is not identified by this measurement. The
  sets use full-screen 1920x1080 linear XRGB/ARGB buffers, so a bandwidth,
  layer-mixing or cluster-pairing limit in the driver is a candidate (inferred, not tested here). A separate source-read item covers it.
- Not covered: smaller windows or other formats that may lift the limit, and
  whether windows spread over a second CRTC give more than four in total.
  Those belong to other items.
