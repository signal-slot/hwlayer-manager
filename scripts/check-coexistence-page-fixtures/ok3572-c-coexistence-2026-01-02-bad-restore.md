# OK3572-C: WP5-07 coexistence trial

Date: 2026-01-02. Synthetic fixture for `scripts/check-coexistence-page.sh`;
no farm identifiers and no real board. The "State after" section neither
names the S49weston restoration path nor the ssh confirmation, on purpose.
Portability evidence only; it counts toward no milestone (not M1, M2 or M3).

## Verdict

Blocked by image for the case WP5-07 asks for (observed 2026-01-02): Weston
14.0.2 on this Buildroot image has no drm-lease support, so the compositor
cannot be a lease client and the two-harness stand-in ran in its place
(inferred, from the verdict lines below).

## Probe before the trial (read-only)

Read from source: the lease support question was settled from the strings of
`weston` and `drm-backend.so` at the pins recorded in `docs/dlm-aarch64.md`.
The connector list was read from sysfs (observed 2026-01-02).

## Order 1: weston on the panel first, then drm-lease-manager

| Item | Value | Tag |
|---|---|---|
| Weston | running on the panel; it is DRM master | observed 2026-01-02 |
| drm-lease-manager | the lease request is refused | observed 2026-01-02 |
| Harness on the refused lease | VERDICT two-planes FAIL: lease refused | observed 2026-01-02 |

## Order 2: drm-lease-manager first, then the clients

Two harness instances ran at the same time, one per lease: modeset PASS on
HDMI-A-1 and two-planes PASS on DSI-1 (observed 2026-01-02). Weston, started
later, exited by itself.

## State after

Weston was stopped for the trial and restarted by hand from the console;
weston is running again and is DRM master of the card (observed 2026-01-02).
drm-lease-manager and the harnesses are stopped; nothing is left.

KVM capture: not measured.