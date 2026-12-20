# Board X: WP5-07 coexistence trial

Date: 2026-01-02. Synthetic fixture for `scripts/check-coexistence-page.sh`;
no farm identifiers and no real board. The two-harness result is missing on
purpose: only one harness is ever mentioned. Portability evidence only; it
counts toward no milestone (not M1, M2 or M3).

## Verdict

Blocked by hardware/image for the case WP5-07 asks for (observed 2026-01-02):
the image's only compositor is not a drm-lease-manager client, and one card
has one DRM master. A harness stand-in ran in its place (inferred, from the
verdict lines below).

## Probe before the trial (read-only)

Read from source: the plane topology comes from the harness source at the pin
recorded in `docs/dlm-aarch64.md`. The connector list was read from sysfs
(observed 2026-01-02).

## Order 1: compositor on the panel first, then drm-lease-manager

| Item | Value | Tag |
|---|---|---|
| Compositor | holds the card from boot | observed 2026-01-02 |
| drm-lease-manager | the lease request is refused | observed 2026-01-02 |
| Harness on the refused lease | VERDICT two-planes FAIL: lease refused | observed 2026-01-02 |

## Order 2: drm-lease-manager first, then the clients

A harness instance ran on the leased output: modeset PASS
(observed 2026-01-02).

## State after

| Item | State | Tag |
|---|---|---|
| Compositor | restored through the init script; running again | observed 2026-01-02, confirmed over ssh |
| Processes | drm-lease-manager and the harness stopped; nothing left | observed 2026-01-02 |

KVM capture: not measured.