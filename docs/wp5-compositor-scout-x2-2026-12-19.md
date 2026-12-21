# WP5 compositor scout on the Armadillo-X2: Weston 14.0.2+imx-3 installed in a container image, observed 2026-12-19

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Read-only look at the Armadillo-X2 (i.MX 8M Plus, Vivante GC7000UL, Armadillo Base OS) for an installed Weston, for [`wp5-compositor-trial-plan.md`](wp5-compositor-trial-plan.md). Raw output (redacted with `scripts/redact-board-log.sh`): `look.txt`. Portability evidence only; nothing here counts toward M1-M3.

**Verdict: Weston 14.0.2+imx-3 installed in the container image `localhost/at-debian-image:latest` (= `:v2.1.0`); no Weston unit or container exists, so it is startable only by a new `podman run` / container conf, not by an existing unit.**

## Observed 2026-12-19 (board `date -u`: 18:19 UTC)

- OS: Alpine Linux v3.24 (3.24.1), Armadillo Base OS, kernel `6.12.105-0-at` aarch64, OpenRC. — observed 2026-12-19
- Host: no `weston`, no `seatd`, no weston-* clients, no Wayland libraries under `/usr/lib`; only `podman` is on the path. — observed 2026-12-19
- OpenRC: no service matches weston, seat or wayland; `podman` and `podman-atmark` are the container services (`podman-atmark` started). — observed 2026-12-19
- Containers: `slint-home-automation` (Exited 0) and `slint-launcher` (Exited 143, 13 days ago), both image `localhost/at-debian-image:latest`. `slint-launcher` is a Slint-written Wayland compositor (`/opt/slint-demo/launcher`, `linuxkms-skia-opengl`, `/dev/dri` + `/dev/galcore`), not Weston; `set_autostart no`. — observed 2026-12-19
- Images: `at-debian-image` `latest` and `v2.1.0` share ID `b6c91d5f5e6d` (322 MB); `v1.1.0` is `d833c90fb97c` (128 MB). — observed 2026-12-19
- Weston inside the images, read from the image archives in `/var/app/volumes/*.tar` (dpkg status and file lists streamed with `tar`, nothing extracted or run): `v2.1.0` ships `weston`, `libweston-14-0` 14.0.2+imx-3, `seatd` 0.9.1-1, `libweston-14/drm-backend.so`, `gl-renderer.so`, `g2d-renderer.so`, `usr/bin/weston`, `weston-debug`, `weston-simple-egl`, `weston-simple-dmabuf-egl`, `weston-simple-shm`, `weston-terminal` and others. `v1.1.0` ships Weston 9.0.0-5. — observed 2026-12-19
- `weston --version` was not run: it needs a running container, which this item forbids. The version is the dpkg package version in the image archive (the archive is the source of the loaded image `b6c91d5f5e6d` by the matching tag/ID, which is inferred). — inferred
- Compositor running: none (ps shows no weston, seatd or launcher process). — observed 2026-12-19
- `/dev/dri`: card0 (GPU, `mix_gpu_ml`), card1 (display subsystem; HDMI-A-1 connected, LVDS-1 disconnected), renderD128; no process holds any of them. — observed 2026-12-19
- debugfs is not mounted (`/sys/kernel/debug/dri` does not exist), root is uid 0 so `sudo` is not needed; the plane list from `.../state` therefore could not be read. Mounting debugfs would change the board, so it was not done. — observed 2026-12-19

## Service states, before and after

OpenRC `rc-status -a` and `podman ps -a` were read at the start and at the end of the look: the same services in the same states, the same two containers (Exited), no weston or seat entry. The `started HH:MM:SS` time of `networkmanager` and `armadillo-twin-agentd` printed 03:04:41 first and 03:05:25 in the second run; the `Exited` and `started` states are unchanged, the clock display shifted (the board's clock is stepped by `chronyd`/`osclock`), which is inferred, not a restart. — observed 2026-12-19

## For a later trial on this board

- The image is the only Weston here. A trial needs a `podman run` of `at-debian-image:latest` with `/dev/dri`, `/dev/galcore`, the Vivante userspace volume and `seatd`, exactly like `slint-launcher.conf` but with `weston --backend=drm` as command; that is a new container, so it needs the farm owner's decision (plan §7 forbids installing a compositor).
- Weston 14.0.2+imx-3 is the NXP i.MX fork; its `state-propose.c` may differ from upstream 14.0.2 (not read).
- The X2 is an `imx8mp` board-runner target for kexec-dev only; see the lease notes before any DRM commit.

## What was not done

No unit, service or container was started, stopped, edited or installed; no DRM commit, no harness run, no KVM or console use. Not measured: the Weston plane assignment, the plane list, any Weston debug output.
