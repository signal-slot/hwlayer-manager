# OK3572-C: WP5-07 coexistence trial, lessee compositor blocked by the image

Date: 2026-01-02. Synthetic fixture for `scripts/check-coexistence-page.sh`;
no farm identifiers and no real board. Portability evidence only; it counts
toward no milestone (not M1, M2 or M3).

## Verdict

Verdict: blocked by the image (read from source, 2026-01-02). The patched
compositor needs a library newer than the one on the board userland, so the
lessee run was not run; the board was not touched beyond a read-only probe.

## Start orders

Order 1 and order 2: not run, the lessee compositor does not start on this
image. The 2026-01-01 results stand (inferred, not repeated).

## Two-harness result, cited

The two-harness drm-lease-manager result is cited, not rerun: both harness
instances ran, one per lease, two-planes PASS (observed 2026-01-01).

## Compositor as lease client

Blocked by the image: not run. The compositor as a lease client cannot be
tried until the image carries the library; the missing symbol was read from
the board library list (observed 2026-01-02).

## State after

The factory compositor was left as found. The probe only read; over ssh,
weston is running (observed 2026-01-02) and `/etc/init.d/S49weston` was not
needed. Nothing was installed on the board.

Not measured: KVM capture, the bypass dependence.
