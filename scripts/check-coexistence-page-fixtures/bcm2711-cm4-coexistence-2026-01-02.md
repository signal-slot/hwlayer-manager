# BCM2711: WP5-07 coexistence trial

Date: 2026-01-02. Synthetic fixture for `scripts/check-coexistence-page.sh`,
shaped like the reTerminal CM4 record (the launcher is not a service, and the
page carries only the observed and inferred tags); no farm identifiers and no
real board. Portability evidence only; it counts toward no milestone (not M1,
M2 or M3).

Rows tagged **observed 2026-01-02** were measured over ssh on that date.

## Verdict

Blocked by hardware/image for the case WP5-07 asks for (observed 2026-01-02):
the image's only compositor, the Slint launcher, is not a drm-lease-manager
client, and one card has one DRM master. The two-harness stand-in ran in its
place (inferred, from the verdict lines below).

## Order 1: compositor on DSI-1 first, then drm-lease-manager

| Item | Value | Tag |
|---|---|---|
| Compositor | started on DSI-1; it holds the card | observed 2026-01-02 |
| drm-lease-manager | starts; the lease request is refused | observed 2026-01-02 |
| Harness on the refused lease | VERDICT two-planes FAIL: lease refused | observed 2026-01-02 |

## Order 2: drm-lease-manager first, then the clients

Two harness instances ran at the same time, one per lease: modeset PASS on
HDMI-A-1 and two-planes PASS on DSI-1 (observed 2026-01-02). The launcher,
started later, exited by itself.

## State after

| Item | State | Tag |
|---|---|---|
| Processes | Launcher, drm-lease-manager and both harnesses stopped; `fuser -v` on the card is empty | observed 2026-01-02 |
| Compositor / display client | None running before, none running after; the launcher ran only by hand inside the trial | observed 2026-01-02 |