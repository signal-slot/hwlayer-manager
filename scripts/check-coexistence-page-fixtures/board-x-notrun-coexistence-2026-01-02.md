# Board X: WP5-07 coexistence trial, one order only

Date: 2026-01-02. Synthetic fixture for `scripts/check-coexistence-page.sh`;
no farm identifiers and no real board. Portability evidence only; it counts
toward no milestone (not M1, M2 or M3).

## Verdict

Blocked by hardware/image for the case WP5-07 asks for (observed 2026-01-02).
The reverse order was not run on this image: the compositor holds the card
from boot and cannot be stopped, so the lease side alone was tried (inferred).

## Probe before the trial (read-only)

Read from source: the plane topology comes from the harness source at the pin
recorded in `docs/dlm-aarch64.md`.

## Order 1: compositor on the panel first, then drm-lease-manager

| Item | Value | Tag |
|---|---|---|
| Compositor | started on the panel | observed 2026-01-02 |
| drm-lease-manager | the lease request is refused | observed 2026-01-02 |
| Harness on the refused lease | VERDICT two-planes FAIL: lease refused | observed 2026-01-02 |

Two harness instances are described in the log above: one on the panel lease
and one on the card, modeset PASS on neither (observed 2026-01-02).

## State after

| Item | State | Tag |
|---|---|---|
| Compositor | restored through the init script; running again | observed 2026-01-02, confirmed over ssh |
| Processes | drm-lease-manager and the harnesses stopped; nothing left | observed 2026-01-02 |

KVM capture: not measured.