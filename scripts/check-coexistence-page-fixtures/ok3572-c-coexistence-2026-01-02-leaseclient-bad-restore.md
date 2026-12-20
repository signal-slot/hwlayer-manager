# OK3572-C: WP5-07 coexistence trial, compositor as lease client

Date: 2026-01-02. Synthetic fixture for `scripts/check-coexistence-page.sh`;
no farm identifiers and no real board. The "State after" section names neither
S49-style restore nor the ssh check, on purpose. Portability evidence only; it counts
toward no milestone (not M1, M2 or M3).

## Verdict

Verdict: the compositor ran as a drm-lease-manager lessee on DSI-1 while the
harness held a second lease on HDMI-A-1 (observed 2026-01-02). Whether the run
still depends on the kernel permission bypass was not measured.

## Probe before the trial (read-only)

Read from source: the lease client support comes from the patched compositor
at the pin recorded in `docs/dlm-aarch64.md`. The lease sizes were inferred
from the connector list.

## Start orders

Order 1 (compositor first, then the harness): not run in this session; the
earlier result of 2026-01-01 stands and is not repeated here.
Order 2 (drm-lease-manager first, then the clients): not run in this session,
same reason.

## Two-harness result, cited

The two-harness drm-lease-manager result is cited from the earlier page, not
rerun: two harness instances ran at the same time, one per lease, modeset
PASS on HDMI-A-1 and two-planes PASS on DSI-1 (observed 2026-01-01).

## Compositor as lease client

The compositor is a lease client of drm-lease-manager: it ran on the DSI-1
lease and the lease was granted (observed 2026-01-02). The harness on HDMI-A-1
returned verdict PASS (observed 2026-01-02).

## State after

The factory compositor was stopped for the trial and restarted by hand
from the console; weston is running again and is DRM
master of the card (observed 2026-01-02). drm-lease-manager, the lessee
compositor and the harness are stopped; the private prefix is removed.

KVM capture: not measured.
