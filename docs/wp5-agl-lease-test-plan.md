# Test plan: the lease route on an AGL image with meta-agl-drm-lease (WP5)

Written 2026-11-29. **This is a plan. Nothing in it was run, built or measured.** No AGL image was built, no
board was booted, no lease was created. Every expectation below is **read from source** (with date and pin) or
**inferred**; every outcome is **not run** and every number is **not measured**. It promises no upstream
acceptance of anything and names no specific device or host. Where a step needs one, it says "a board that
the farm provides for the run".

## 1. Question and scope

Question: on an AGL image built with the `agl-drm-lease` feature, can `tools/drm-harness` (as lessee, source
`dlm`) get a DRM lease from `drm-lease-manager`, drive the leased output through `composition-drm`, and lose it
cleanly when the lease is revoked? Optional second question: does the Weston that the same image ships, started
as a lease client, show its output on a second leased connector at the same time?

Out of scope: building the image (this doc only says what to build), any performance claim, any change to the
repository's code, and the proposal itself (owner decisions).

## 2. Image to build (plan, not built)

Sources, **read from source (2026-11-28)** in `docs/agl-weston-version-source.md`:

| Item | Value | Tag |
|---|---|---|
| Layer | `meta-agl/meta-agl-drm-lease` (a directory of `meta-agl`, not its own repository) | read from source (2026-11-28) |
| Branches read | `vimba` (current, inferred) and `unagi` (earlier); the plan builds `vimba` first | read from source (2026-11-28) |
| `meta-agl` tips | `vimba` `cc2a18eb5641d8a32c83117fefe39555bfcd8d60`, `unagi` `d0f97441e3fb909155e0547a5cbf8ae913db6175` | read from source (2026-11-28) |
| Feature | `aglsetup.sh ... agl-drm-lease` (template `meta-agl/templates/feature/agl-drm-lease/`); sets `AGL_FEATURES += "agl-drm-lease"` | read from source (2026-11-28) |
| Weston | `weston_15.0.%` on `vimba`, `weston_13.0.%` on `unagi`; the exact point release comes from the OE-core revision of the AGL manifest | read from source (2026-11-28); point release not read |
| Weston lease option | `PACKAGECONFIG[drm-lease]` = `-Ddrm-lease=true`, depends on `drm-lease-manager`; added by AGL's own patches, not upstream Weston | read from source (2026-11-28) |
| drm-lease-manager | recipe `SRCREV` `e9cd6b5c03f707709310b0ab91e9b9da41c296e5` (`vimba`), `e8d3ddade5e1c29593a78d73eb1314fe349de434` (`unagi`); recipe `LICENSE = "Apache-2.0"`; `libdlmclient` is a split package; service `drm-lease-manager.service` | read from source (2026-11-28) |
| Lease config | `drm-lease-manager-init` installs `/etc/xdg/drm-lease-manager/drm-lease-manager.ini`, per machine | read from source (2026-11-28) |

The Weston lease patches (`0001-backend-drm-Add-method-to-import-DRM-fd.patch`, `0002-Add-DRM-lease-support.patch`,
`0001-compositor-do-not-request-repaint-in-output_enable.patch`) are named in `docs/agl-weston-version-source.md`
section 3. Their content is the subject of `docs/agl-drm-lease-patches-source.md`, which is **not on this tip
(checked 2026-11-29)**, so this plan does not rely on what the patches change. Once it merges, sections 2 and
5 should be checked against it (planner follow-up, not done here).

Plan for the image:

1. Pick a machine that `meta-agl-drm-lease` supports or can be given: its README lists Renesas R-Car Gen3 as
   tested (read from source, 2026-11-28); `raspberrypi` and `sparrow-hawk` have dynamic layers there. Whether the
   chosen board's display driver can create a lease is **not known**; the kernel side is `docs/drm-lease-source.md`.
2. Build the smallest image that has Weston and the lease client support (`packagegroup-drm-lease-client-support`
   exists in `meta-agl-devel/meta-agl-ic-container`, read from source 2026-11-28), plus a way to copy files and
   run commands as root (the farm supplies the access).
3. Record, before any run: the manifest revisions, the Weston recipe version, the installed Weston version
   (`weston --version`), whether `weston --help` lists `--drm-lease`, and the kernel version. All **not
   observed** until the build exists.

The i.MX95 case is separate: `docs/weston-imx-lease.md` records why the NXP image is not this route. Whether an
AGL BSP exists for i.MX95 was **not read** here.

## 3. Deploying the harness (plan)

The harness is a board tool built outside the image:

1. Cross-build static aarch64 binaries from a clean checkout with
   `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`
   (`tools/drm-harness/README.md`, "Build"). Static musl, so the image's libc does not matter (read from source,
   `scripts/cross-aarch64-README.md`). For an image of another architecture the build must be redone for that
   target: not planned here.
2. The image already has `drm-lease-manager` from the recipe. The pinned-source static build of
   `docs/dlm-aarch64.md` (commit `68c48758c46d93c8e83abb2fb1ec168fa13d1a53`) is only a fallback if the image's
   copy cannot be used; it is a different revision from the recipe's, which a record must say.
3. Copy `drm-harness` to a writable directory on the image (not the rootfs image itself) and run it as root.
4. Pass `--source dlm --lease <NAME> --dlm-dir <DIR>` where `<DIR>` is the daemon's runtime directory (default
   `/var/run/drm-lease-manager`) and `<NAME>` is a lease name from the ini. Lease names look like
   `card0-HDMI-A-1` in the layer README (read from source, 2026-11-28).
5. Use `--profile generic` unless the board has a `DriverProfile` of its own.

## 4. Expected behaviour (inferred from source; not observed)

From `docs/wp5-lease-route-sequence.md` (route A, if present on the tip you read) and `docs/dlm-aarch64.md`,
**read from source**, not seen on any board:

| # | Step | Expected | Tag |
|---|---|---|---|
| E1 | Image boots, `drm-lease-manager.service` starts and owns DRM master of the card | service active; Weston is not started on the same card, or is a lease client | inferred |
| E2 | A socket appears at `<DIR>/<NAME>` for each configured lease | one socket per lease in the ini | inferred |
| E3 | Harness connects, gets one byte plus a lease fd (`SCM_RIGHTS`) | `drm-harness` opens the output | inferred |
| E4 | The lease fd exposes only the leased connector, CRTC and planes | the harness reports only those | inferred |
| E5 | `drm-harness --source dlm ... two-planes` commits a two-plane frame | atomic commits succeed; the picture is on the leased connector | inferred |
| E6 | The lessor revokes the lease (daemon stop) | harness frames fail with `DeviceLost`, once, then the output is gone | inferred |
| E7 | Weston as a lease client: `weston --drm-lease=<NAME>` for a second lease | Weston starts on that connector only | inferred |
| E8 | Daemon stopped | leases are revoked, Weston lease clients lose their output | inferred |

Anything outside this table is not expected and not planned. The harness `revoke` scenario runs only with
`--source kernel-lease`, so E6 uses the daemon, not that scenario.

## 5. Procedure (plan, in order)

Each step records its command line, exit status, the log, and the date. Stop at the first failure and record it;
do not work around it on the first run.

1. P0 preflight: record the items of section 2, step 3. No lease yet.
2. P1 daemon: start `drm-lease-manager` the way the image does (service), with `-v` for the log. Record its
   log up to the first listening line. Pass: E1, E2.
3. P2 client smoke: `dlm-client-test` from the same package, if installed, against one lease. Pass: E3, E4.
   If the binary is not installed, mark P2 **not run** and continue.
4. P3 harness `combos`, then `two-planes`, with `--source dlm`. Pass: E5. Hold the picture for a capture if the
   farm provides one.
5. P4 revocation: stop the daemon while the harness is running. Pass: E6.
6. P5 Weston lease client, only if the image has a second leased connector: start `weston --drm-lease=<NAME>`
   for one lease while the harness uses another. Pass: E7. Otherwise **not run**.
7. P6 restore: stop everything started, return the board to the state the farm expects, and record that.

## 6. Pass and fail criteria

| Result | Meaning |
|---|---|
| PASS | P1 to P4 meet E1 to E6 on the logs, and the picture of P3 is seen on the leased connector (capture or a person's note). P5 is stated separately |
| PASS (partial) | P1 to P3 meet E1 to E5 but there is no display capture; say what was seen instead |
| FAIL | Any of E1 to E6 not met: record the step, the log and the error number. A daemon refusal to create a lease is a result about that board's driver, not about the harness |
| BLOCKED | The image does not build or boot, or the machine has no usable lease-capable connector. State which; do not guess a cause |
| NOT RUN | The state of this document today |

No timing criterion is set: nothing here is a performance test, and no number would be comparable with
`docs/m1-imx95-report.md`.

## 7. What to record

In a new file under `docs/platform-capabilities.md` (name chosen at run time, dated), with these tags:

- observed (with date): manifest and layer revisions, `weston --version`, the Weston package version, whether
  `weston --help` shows `--drm-lease`, the kernel version, the drm-lease-manager revision and the ini used (plane
  IDs are fine; no addresses, serials or credentials).
- observed (with date): the daemon log, the harness output of each step, exit statuses, the capture file name
  and how it was taken.
- not measured: anything else (latency, CPU, memory, frame drops).
- inferred: a cause, if given, marked as such.

Also record whether the Weston lease support seen is the AGL patch set and not upstream, using the version
facts of `docs/weston-release-read.md`.

## 8. Risks and open points

- The AGL image may use a Weston or drm-lease-manager revision other than the ones read; the plan records the
  revisions rather than assuming them.
- `docs/agl-drm-lease-patches-source.md` is not on this tip; the patch behaviour is therefore unread here.
- The kernel-side lease behaviour of the chosen board's driver is unknown; the plan may end as BLOCKED.
- Building an AGL image is large (disk, network, time). Who builds it, and where, is an owner decision, not
  made here.
- Nothing here has been checked against a running AGL system.
