# Buildroot's weston package: what it can build, and whether it can be a drm-lease-manager client (WP5-07 case c)

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Written 2026-12-20 for plan #473, item `buildroot-weston-source`. Portability evidence only; this page is outside the milestones and says nothing about them. No board was touched, nothing was built, no existing doc was edited.

Every statement is tagged **read from source (2026-12-20, file, commit)**, **observed (date)** (taken from another dated page of this repository), **inferred**, or **not measured**.

## 1. Tag and commit read

| Item | Value | Tag |
|---|---|---|
| Repository | upstream Buildroot, `https://gitlab.com/buildroot.org/buildroot.git`, blobless clone in the project dependency cache | observed (2026-12-20) |
| Tag chosen | `2026.02.3`, commit `679b9ead7620bbf193620d1ebf56f53c1764d37a` (committer date 2026-06-16) | read from source (2026-12-20, `git rev-parse 2026.02.3^{commit}`, 679b9ead) |
| Why this tag | It is the newest release tag whose `package/weston/weston.mk` has `WESTON_VERSION = 14.0.x`. Walking the release tags newest first: `2026.11` has 16.0.0, `2026.08` to `2026.08.3` have 15.0.1, `2026.05` to `2026.05.3` have 15.0.0, `2026.02.1` to `2026.02.3` have 14.0.2 | read from source (2026-12-20, package/weston/weston.mk, tags 2026.02.3, 2026.05, 2026.08.3, 2026.11) |
| Last change to the weston package at that tag | commit `cc6ace8158a7f2635f5d2bd6243387aa41601384` (2026-05-29) | read from source (2026-12-20, `git log -1 2026.02.3 -- package/weston`, 679b9ead) |
| Weston version in that tag | `WESTON_VERSION = 14.0.2`, source from the upstream Weston release tarball (`weston-14.0.2.tar.xz`) | read from source (2026-12-20, package/weston/weston.mk:7-9, 679b9ead) |

For comparison, the image on the OK3572-C reports Buildroot 2025.02.7 and `weston 14.0.2` (observed 2026-12-19, `docs/wp5-compositor-scout-ok3572-2026-12-19.md`). Tag `2025.02.7` is commit `0bb49547c347ecd0181cdb1ee5de9b591cb9d5c7` and has `WESTON_VERSION = 14.0.1` (read from source, 2026-12-20, package/weston/weston.mk, 0bb49547). So the image's Weston is **not** what upstream Buildroot 2025.02.7 builds: the vendor either changed the package or built Weston another way (inferred; the vendor tree was not read, see section 6).

## 2. Meson options the package sets (2026.02.3)

All lines are `package/weston/weston.mk` at 679b9ead, read from source (2026-12-20).

| Option | Value | Line |
|---|---|---|
| `-Ddoc` | `false` | 20 |
| `-Dremoting` | `false` | 21 |
| `-Dbackend-vnc` | `false` | 22 |
| `-Dtools` | `calibrator,debug,info,terminal,touch-calibrator` | 23 |
| `-Dsimple-clients` | list built from `BR2_PACKAGE_WESTON_SIMPLE_CLIENTS` and GL | 73 |
| `-Dimage-jpeg`, `-Dimage-webp` | by `BR2_PACKAGE_JPEG_TURBO`, `BR2_PACKAGE_WEBP` | 41, 44, 49, 52 |
| `-Drenderer-gl`, `-Dpipewire`, `-Dbackend-pipewire` | by EGL, GBM and GLES availability (pipewire also needs the DRM backend) | 55-70 |
| `-Dbackend-rdp`, `-Dbackend-drm`, `-Dbackend-headless`, `-Dbackend-wayland`, `-Dbackend-x11` | by `BR2_PACKAGE_WESTON_{RDP,DRM,HEADLESS,WAYLAND,X11}` | 76-105 |
| `-Dbackend-default` | `BR2_PACKAGE_WESTON_DEFAULT_COMPOSITOR` (string) | 108 |
| `-Dxwayland`, `-Dbackend-drm-screencast-vaapi`, `-Dcolor-management-lcms`, `-Dsystemd`, `-Dtest-junit-xml` | by the matching Buildroot package | 111-143 |
| `-Dshell-desktop`, `-Dshell-fullscreen`, `-Dshell-ivi`, `-Dshell-kiosk`, `-Dscreenshare`, `-Ddemo-clients` | by `BR2_PACKAGE_WESTON_*` | 146-180 |

Dependencies (line 15-17): `host-pkgconf wayland wayland-protocols libxkbcommon pixman libpng udev cairo libinput libdisplay-info libdrm seatd`. `-Dsystemd` follows `BR2_PACKAGE_SYSTEMD` (lines 131-136), so a SysV image such as the OK3572-C gets `-Dsystemd=false` (inferred for that image, from the package logic; the vendor build was not read).

## 3. Is any option a lease option?

| Question | Answer | Tag |
|---|---|---|
| Does `weston.mk` pass any meson option with `lease` or `dlm` in its name? | No | read from source (2026-12-20, package/weston/weston.mk, 679b9ead) |
| Does `package/weston/Config.in` expose a lease symbol? | No. Its symbols are the default compositor choice, the DRM, RDP, headless, Wayland and X11 backends, XWayland, the four shells, screenshare, simple clients and demo clients | read from source (2026-12-20, package/weston/Config.in, 679b9ead) |
| Does the package carry a lease patch? | No. `package/weston/` holds `Config.in`, `weston.hash`, `weston.mk` and one patch, `0001-build-Allow-libdisplay-info-0.3.0.patch` (a backport for libdisplay-info 0.3.0 in the DRM backend) | read from source (2026-12-20, package/weston/, 679b9ead) |
| Do `lease` or `dlm` occur in `package/weston/` at all? | Only inside the URL text `releases` of `WESTON_SITE` (and `release` words in the RDP help); no lease feature | read from source (2026-12-20, `git grep -i 'lease\|dlm' package/weston`, 679b9ead) |
| Does upstream Weston 14.0.2 itself have a lease meson option? | No Weston lease option was found in the trees read on 2026-11-28 (`12.0.5` and `16.0.2`: no `lease` word in `meson_options.txt` or anywhere), and Weston 14.0.2 was not read there. For 14.0.2 see the item `weston14-lease-client-source` | observed (2026-11-28, `docs/weston-drm-lease-source-read.md`); 14.0.2 not measured here |

So the package exposes no lease option (read from source). Even with every `BR2_PACKAGE_WESTON_*` symbol set, `weston.mk` cannot add `--drm-lease` (inferred from the above).

## 4. Does Buildroot package drm-lease-manager, libdlmclient or an AGL lease patch?

| Question | Answer | Tag |
|---|---|---|
| Any package named `drm-lease-manager`, `libdlmclient` or `dlmclient` | None: no path under `package/` matches `drm-lease`, `libdlm`, `dlmclient` or `lease-manager` | read from source (2026-12-20, `git ls-tree -r --name-only 2026.02.3 package`, 679b9ead) |
| Same check in other tags | Also none at `2025.02.7` (0bb49547), `2025.08` (3386677f), `2026.08.3` (28a9639599778b052b72ac15045f42f96d917743) and `2026.11` (fdd5941e9753447802dc5fdcd67da3fc31f86659) | read from source (2026-12-20, same command per tag) |
| Any file in the whole tree mentioning `drm-lease`, `drm_lease` or `libdlmclient` | None | read from source (2026-12-20, `git grep -li` over the tree, 679b9ead) |
| AGL lease patches (`meta-agl-drm-lease`, `0001`/`0002` Weston patches) in Buildroot | None: the only Weston patch is the libdisplay-info one (section 3). The AGL patches are Yocto-layer patches, described in `docs/agl-drm-lease-patches-source.md`; they add `--drm-lease=<name>` and a meson boolean `drm-lease` (default false, needs `libdlmclient`) to a 13.0.x Weston | read from source (2026-12-20, package/weston/, 679b9ead); AGL part observed (2026-11-29, `docs/agl-drm-lease-patches-source.md` rows 5, 6, 10) |
| libdrm in the tag | `LIBDRM_VERSION = 2.4.131`; the daemon needs `>= 2.4.89` | read from source (2026-12-20, package/libdrm/libdrm.mk, 679b9ead); daemon requirement observed (2026-11-28, `docs/dlm-aarch64.md`) |

## 5. What a person would have to add for route C (inferred)

Route C is "Weston as a drm-lease-manager client on the OK3572-C". All items are **inferred** from sections 2 to 4 and from the AGL patch description; none was built or tried.

1. A `drm-lease-manager` package (meson; it needs libdrm and a TOML library, `docs/dlm-aarch64.md`) and the `libdlmclient` library it ships, in the image.
2. A Weston that has a lease client. Upstream Buildroot's package has none, so that means either carrying the two AGL patches (written against 13.0.x, so they would have to be checked against 14.0.2 first; that is item `weston14-lease-client-source`) or an equivalent change to `compositor/main.c`, plus `-Ddrm-lease=true` added to `WESTON_CONF_OPTS` and `drm-lease-manager` added to `WESTON_DEPENDENCIES` (a package patch or a `BR2_EXTERNAL` override of `weston.mk`).
3. A rebuilt Weston on the board, not a config change: the Weston on the board is 14.0.2 and a build with that option on would replace the vendor binary (inferred). On the board this is outside what the coexistence session may change (board-side changes are limited and undone), so a person would rebuild the image or the single package offline first.
4. An init script (SysV) that starts the daemon before Weston, with a lease configuration for the connectors and planes, and `weston --drm-lease=<lease name>` instead of the plain DRM backend start in `/etc/init.d/S49weston` (observed 2026-12-19, `docs/wp5-compositor-scout-ok3572-2026-12-19.md`).
5. Nothing at the kernel or libdrm level (lease ioctls are in the kernel DRM core; see `docs/kernel-drm-lease-uapi-source.md`), but that the board's RK3572 kernel allows them was not measured here.

Conclusion for the trial: with the image as found, case (c) is **blocked by the image** (the running Weston has no `--drm-lease` and the image has no `libdlmclient`, per the preflight item); and upstream Buildroot would not remove that block by itself, because it ships neither a lease client nor the daemon (read from source, sections 3 and 4). It is not blocked by Weston or Buildroot in principle: a person can add the pieces above (inferred).

## 6. The Forlinx BSP

The Forlinx OK3572-Linux BSP tree (the vendor's Buildroot fork, its `package/weston` and its patches) is **not public**. This page did not read it and says nothing about its contents. Whether the vendor build carries a lease patch, builds `libdlmclient`, or why its Weston is 14.0.2 on a Buildroot 2025.02.7 base, is **not measured**; only the board itself (the preflight item) can show what the binary contains.

## 7. Limits

- Only upstream Buildroot tags were read. No `git.buildroot.net` mirror, no branch and no `master` was read.
- The meson options of Weston itself at 14.0.2 were not read here.
- Nothing about the board's behaviour is claimed; no address, host name or credential is in this page.
