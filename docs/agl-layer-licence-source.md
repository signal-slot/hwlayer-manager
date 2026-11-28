# Licence of the meta-agl-drm-lease layer (not read)

Written 2026-11-29 for plan item agl-layer-licence. It is the source doc for the layer-licence part of WP5-05 and the lease route in `docs/wp5-proposal.md`.

**Result: the layer's licence is not read.** No file of the layer was fetched in this item, so every licence fact below is **not read**.

Tags: **observed (date)** is something this item ran and saw. **not read** means nobody has read it. **inferred** is a conclusion from other rows.

## 1. What was tried

| Source | Attempt | Result |
| --- | --- | --- |
| `https://gerrit.automotivelinux.org/gerrit/AGL/meta-agl` | `git clone --depth 1` into the task's temp directory | not run: the sandbox of this worker refused the command (approval needed, none could be given in an unattended run). observed (2026-11-29) |
| `https://github.com/automotive-grade-linux/meta-agl` | `git ls-remote ... HEAD` | succeeded: the mirror answers and its `HEAD` was `bd03d3355cbb58d3fb9be7784f87e7748178aa5d`. observed (2026-11-29). This lists a ref only; no file was read |
| same mirror | `git clone --depth 1` into the task's temp directory | not run: refused by the sandbox in the same way. observed (2026-11-29) |
| same mirror | `curl` of one raw file at that commit | not run: refused by the sandbox. observed (2026-11-29) |

Earlier item contrib-policy-read recorded that the AGL git host blocked its fetch. This item could not tell whether the host itself blocks a clone, because the clone commands never ran. The blocker found here is the worker's command permission, not the AGL host.

## 2. Facts that are not read

| Question | Status |
| --- | --- |
| Commit of the layer that holds `meta-agl-drm-lease` | **not read**. The mirror `HEAD` above is a candidate pin, not a read commit |
| Layer `LICENSE` / `COPYING` files | **not read** |
| `LICENSE` and `LIC_FILES_CHKSUM` of the `drm-lease-manager` recipe | **not read** |
| `LICENSE` of the Weston bbappend | **not read** |
| Licence lines in the patch headers | **not read** |

Nothing is said here about whether the layer is MIT, Apache-2.0 or another licence. Bitbake layers often carry a layer-wide licence for recipe and patch files that differs from the licence of the packaged software, so the recipes' `LICENSE` lines are not a substitute for the layer file. That is **inferred** from common Yocto practice, not read from this layer.

## 3. To finish the read

Rerun on a worker that may run `git clone`:

1. Clone the mirror or the gerrit URL above and record `git rev-parse HEAD`.
2. Read the layer's `LICENSE`/`COPYING`, the `LICENSE`/`LIC_FILES_CHKSUM` lines of the `drm-lease-manager` recipe and the Weston bbappend, and the licence lines (not the bodies) of the patch headers.
3. Replace section 2 with rows tagged read from source (date) and the commit.

## 4. What the owner would still have to decide

Independent of the unread facts:

- Whether the project offers anything to the AGL layer at all. Which licence applies to a change to a recipe or patch in that layer is only known after the read above.
- Whether `docs/third-party-licences.md` should list the layer. It does not yet, and this item did not edit it.
