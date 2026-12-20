# drm-lease-state-snapshot

`scripts/drm-lease-state-snapshot.sh [ROOT [WORKDIR]]` prints a read-only
snapshot of the DRM lease state on a board. It replaces the ad hoc
`state.sh` of the 2026-12-20 OK3572-C session. POSIX sh plus busybox-compatible
tools (`awk`, `tr`, `readlink`, `date`). It writes nothing anywhere and never
touches DRM, udev or seat configuration.

- `ROOT`: prefix for `/proc`, `/sys` and the socket path (default empty, so a
  board uses the real paths; tests use a fake root).
- `WORKDIR`: optional; used as the dlm runtime path when `DLM_RUNTIME_PATH`
  is not set. Nothing is written there.

Sections, each headed `=== name`, in this order: `date` (UTC), `processes`
(comm or args matching weston, drm-lease-manager, drm-harness), `connectors`
(`card0-*` status and enabled), `debugfs state` (crtc/plane lines with
enable, active, fb, crtc-pos, allocated by), `clients` (debugfs verbatim),
`holders` (`/proc/*/fd` links to `/dev/dri/card0`), `dlm sockets` (sockets in
the runtime path). Missing debugfs prints `unavailable`. Reading debugfs
needs root on a board.

Test: `sh scripts/drm-lease-state-snapshot.test.sh` (synthetic fake root).

Status: unused on a board until a session runs it (not observed).
