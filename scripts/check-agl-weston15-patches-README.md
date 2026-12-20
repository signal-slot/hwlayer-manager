# check-agl-weston15-patches

Host check that the three AGL drm-lease patches apply to a pinned Weston
15.0.x commit. Portability evidence only, never M1, M2 or M3. Separate from the
aarch64 cross-build.

```
sh scripts/check-agl-weston15-patches.sh DIR       # DIR under $CONNECTED_DEPS_DIR, never /tmp
sh scripts/check-agl-weston15-patches.test.sh      # offline test
```

## What it does

1. Fetches `meta-agl` at the full commit `3cb893411904a7fe1ff27e9c76011c8210f012ce`
   (the pin of `docs/weston-14.0.2-lease-client-source.md`) and Weston at the
   commit `de09947fc128d4c7af3d8e292a1044a812aee954` (the tag `15.0.2`, peeled).
   Pins are full hashes only; override with `META_AGL_COMMIT`, `WESTON_COMMIT`
   (and `*_URL` for mirrors).
2. Reads the patch list from `weston_agl-drm-lease.inc` `SRC_URI`, in that order,
   and applies each one cumulatively to the Weston tree: `git apply --check`,
   then `git apply`; if the check fails, `git apply --3way` is tried (a `NOTE`
   line says so). One line each: `PATCH <name> APPLIES|FAILS`.
3. Optional native configure with `-Ddrm-lease=true`, against a host build of
   libdlmclient from the pins of `scripts/build-dlm-aarch64.sh`. It needs meson,
   ninja, pkg-config, a C compiler and host libdrm, plus whatever Weston's
   meson needs; otherwise `NATIVE-CONFIGURE SKIPPED <reason>`. `WESTON_NATIVE=0`
   skips it.
4. `OVERALL PASS` (exit 0) or `OVERALL FAIL` (exit 1). Usage or fetch errors exit 2.

The Weston checkout is reset clean at the end.

## Choice of tag

`docs/agl-weston15-lease-build-source.md` had not landed when this was written,
so the tag was not taken from it. The bbappend names only `weston_15.0.%`
(read from source), so the newest 15.0.x release tag, `15.0.2`, is the default
(inferred). Other 15.0.x commits: set `WESTON_COMMIT`.

## Observed 2026-12-20

Run on a host without meson, so the native configure was skipped (observed
2026-12-20). The `PATCH` lines are the result of `git apply --check` followed
by `git apply` on the clean 15.0.2 tree (observed 2026-12-20).

```
META_AGL 3cb893411904a7fe1ff27e9c76011c8210f012ce
WESTON de09947fc128d4c7af3d8e292a1044a812aee954
PATCH 0001-backend-drm-Add-method-to-import-DRM-fd.patch APPLIES
PATCH 0002-Add-DRM-lease-support.patch APPLIES
PATCH 0001-compositor-do-not-request-repaint-in-output_enable.patch APPLIES
NATIVE-CONFIGURE SKIPPED missing host tools: meson
OVERALL PASS
```

Not measured: that Weston 15.0.2 plus the patches compiles, links or runs;
the native configure; tags 15.0.0 and 15.0.1.
