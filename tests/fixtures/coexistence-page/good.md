# Board X: WP5-07 coexistence trial

Date: 2026-01-02. Synthetic fixture (good page) for
`scripts/check-coexistence-page.sh`: no farm identifiers, no real board, no
addresses. Portability evidence only; it counts toward no milestone (not M1,
M2 or M3).

## Verdict

Blocked by the image for the case WP5-07 asks for (observed 2026-01-02): the
image's only compositor is not a drm-lease-manager client, so the
compositor-as-lease-client case was not run. The two-harness stand-in ran in
its place (inferred, from the CASE lines below).

## Probe before the trial (read-only)

Read from source: the plane topology comes from the harness source at the pin
recorded in `docs/dlm-aarch64.md`. The connector list was read from sysfs
(observed 2026-01-02).

## Order 1: compositor on the panel first, then the lease manager

| Item | Value | Tag |
|---|---|---|
| Compositor | started on the panel; it holds the card | observed 2026-01-02 |
| drm-lease-manager | starts; the lease request is refused | observed 2026-01-02 |
| Harness on the refused lease | lease refused (EBUSY) | observed 2026-01-02 |

## Order 2: the lease manager first, then the clients

Two harness instances ran at the same time, one per lease: modeset PASS on the
first output and two-planes PASS on the second (observed 2026-01-02). The
compositor started later and exited by itself.

## coexistence-summary output

```text
CASE weston-first dlm-hdmi=refused(commits n/a) dlm-dsi=not-given(commits n/a) dlm=refused RESULT COEXIST-SECOND-MASTER-FAILED
CASE dlm-first dlm-hdmi=lease(commits ok=2 fail=0 errors=-) dlm-dsi=lease(commits ok=2 fail=0 errors=-) dlm=not-given RESULT COEXIST-OK
OVERALL COEXIST-SECOND-MASTER-FAILED
```

## State after

| Item | State | Tag |
|---|---|---|
| Compositor | restored through the init script (S49weston); running again | observed 2026-01-02, confirmed over ssh |
| Processes | drm-lease-manager and both harnesses stopped; nothing left | observed 2026-01-02 |

KVM capture: not measured.