# Licence of the meta-agl-drm-lease layer

Written 2026-11-29 for plan item agl-layer-licence. It records the licence facts of the `meta-agl-drm-lease` layer for WP5-05 and the lease route in `docs/wp5-proposal.md`. It does not read the patch bodies; `docs/agl-drm-lease-patches-source.md` covers them.

Tags: **read from source (2026-11-29)** means read in a file of the clone named below on that date. **inferred** is a conclusion from other rows. **not read** means nobody has read it. Every fit or compatibility statement is inferred, not legal advice.

## 1. What was read

- Source: `https://gerrit.automotivelinux.org/gerrit/AGL/meta-agl`, `git clone --depth 1`, branch `master`. read from source (2026-11-29).
- Commit: `3cb893411904a7fe1ff27e9c76011c8210f012ce` (shallow clone, `.git/shallow`). read from source (2026-11-29).
- The layer is the directory `meta-agl-drm-lease/` of that repository (it also holds the other AGL layers). The GitHub mirror `https://github.com/automotive-grade-linux/meta-agl` was not cloned; its `HEAD` on 2026-11-29 (`bd03d3355cbb58d3fb9be7784f87e7748178aa5d`) differs from the commit read, so the two were not compared. observed (2026-11-29).

## 2. Licence files of the repository

The layer has no `LICENSE` or `COPYING` file of its own. The repository root has `LICENSE`, `LICENSE.MIT` and `LICENSE.GPL-2.0-only`. read from source (2026-11-29).

`LICENSE` at the root states (paraphrased, read from source (2026-11-29)):

- The AGL layers are under different licences, a mix of MIT and GPLv2.
- All metadata (`.bb`, `.bbappend`, `.bbclass`, `.inc`, `templates/*` and similar) is MIT licensed unless otherwise stated.
- Source code included in tree for individual recipes (for example patches) is under the `LICENSE` stated in the associated recipe unless otherwise stated.
- Any other file (scripts) is under the licence explicitly stated, or defaults to GPL version 2 only.

`meta-agl-drm-lease/README.md` and `meta-agl-drm-lease/ai-coding.md` carry no licence statement. The `ai-coding.md` file points to AGL's AI-coding-assistants page (not read here; see `docs/agl-contribution-policy-read` items). read from source (2026-11-29).

## 3. Recipe `LICENSE` lines

| Recipe | `LICENSE` | `LIC_FILES_CHKSUM` | Note |
| --- | --- | --- | --- |
| `recipes-graphics/drm-lease-manager/drm-lease-manager_git.bb` | `Apache-2.0` | `file://LICENSE;md5=3b83ef96387f14655fc854ddc3c6bd57` | source `git://gerrit.automotivelinux.org/gerrit/src/drm-lease-manager`, `SRCREV` `e9cd6b5c03f707709310b0ab91e9b9da41c296e5`, `PV` `0.2+git` |
| `recipes-graphics/drm-lease-manager/drm-lease-manager-init.bb` | `MIT` | `file://${COMMON_LICENSE_DIR}/MIT;md5=0835ade698e0bcf8506ecda2f7b4f302` | init and config files |
| `dynamic-layers/meta-qt6/recipes-qt/qt-drm-lease/qt-drm-lease_1.0.bb` | `BSD-3-Clause` | `file://${COMMON_LICENSE_DIR}/BSD-3-Clause;md5=550794465ba0ec5312d6919e203a55f9` | |
| `recipes-support/tomlc/tomlc17_git.bb` | `MIT` | `file://LICENSE;md5=b39f4d8d02338aa382a2dde5592173ef` | |
| `recipes-support/tomlc/tomlc99_git.bb` | `MIT` | `file://LICENSE;md5=606ec2ecca9fcf1170f71df9104a7d29` | |
| `recipes-support/fff/fff_git.bb` | `MIT` | `file://LICENSE;md5=ae0c5f671972941881237cb85e1c74b2` | |

All rows read from source (2026-11-29). The `drm-lease-manager` licence here is the recipe's declaration; the LICENSE file of the upstream source at that `SRCREV` was not read in this item (`docs/third-party-licences.md` holds the project's own read).

The bbappends `weston_15.0.%.bbappend` and `weston_agl-drm-lease.inc`, `kmscube_git.bbappend`, `psplash_git.bbappend` and the other `*_agl-drm-lease.inc` files set no `LICENSE`. Only `psplash_agl-drm-lease.inc` sets `LIC_FILES_CHKSUM` (`file://psplash.h;beginline=1;endline=8;md5=db1ed16abf4be6de3d79201093ac4f07`) and no `LICENSE`. read from source (2026-11-29). The Weston patches therefore take the licence of the Weston recipe they patch; that recipe is not in this layer, so its `LICENSE` is **not read** here (`docs/wp5-proposal.md` and `docs/weston-lease-src-read` items cover Weston's own MIT licence).

## 4. Licence lines in patch headers

Headers only were searched for `License`, `Licence`, `SPDX`, `Copyright` lines in the Weston, kmscube and tomlc17 patches. None has such a line. The headers carry `Upstream-Status` and `Signed-off-by` lines only. read from source (2026-11-29).

| Patch | `Upstream-Status` | `Signed-off-by` lines |
| --- | --- | --- |
| Weston `0001-backend-drm-Add-method-to-import-DRM-fd.patch` | Pending | 2 |
| Weston `0002-Add-DRM-lease-support.patch` | Pending | 3 |
| Weston `0001-compositor-do-not-request-repaint-in-output_enable.patch` | Pending | 2 |
| kmscube `0001-Add-DRM-lease-support.patch` | Backport | 1 |
| tomlc17 `0001-Avoid-build-error-that-is-caused-by-compile-options.patch` | Pending | 1 |

The other patches (psplash, Qt, Mesa, linux-renesas) were not searched. not read.

## 5. What follows

- **inferred:** a patch with no licence line inherits the licence of the recipe it patches, per `LICENSE` at the root. The three Weston patches would then be under Weston's licence (MIT, per Weston's own tree; not read here), not the layer's metadata MIT, because the root `LICENSE` ties patches to the recipe's `LICENSE`. The Weston recipe is outside this layer, so the exact value is not read.
- **inferred:** the layer's own recipes, bbappends and `.inc` files are MIT. A recipe or `.inc` change offered to this layer would be MIT-licensed, while this repository is Apache-2.0.
- **inferred:** `drm-lease-manager` is declared Apache-2.0 by the layer, the same licence as this repository, so linking or redistributing `libdlmclient` alongside this code raises no licence difference at the recipe level.
- **not measured / not read:** whether the `LICENSE` file inside `drm-lease-manager` at `e9cd6b5c…` matches the checksum above; the licences of the other patches in the layer.

## 6. What the owner would still have to decide

- Whether a contribution to this layer, if any, is offered under MIT (the layer's metadata licence) given the repository is Apache-2.0. `docs/licence-compat-note` items cover the MIT/Apache-2.0 question; this doc only supplies the layer's side.
- Whether to read the Weston recipe licence and the licence file of `drm-lease-manager` at the pinned `SRCREV` before any offer. Not done here.
- The layer's contribution process (Gerrit, sign-off, AI-coding-assistant rules) is outside this doc; see the AGL contribution-policy item.
