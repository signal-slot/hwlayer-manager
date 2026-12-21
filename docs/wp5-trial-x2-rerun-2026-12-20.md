# WP5 trial on the Armadillo-X2, rerun of 2026-12-20: kernel TEST_ONLY of the advice with the `full_output`-carrying harness (gap T12)

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This page reruns the board leg of [`wp5-trial-x2-2026-12-20.md`](wp5-trial-x2-2026-12-20.md) on the Atmark Armadillo-X2 (i.MX 8M Plus, `imx-drm` on LCDIFv3). The earlier record's `TEST_ONLY` rows were taken before `liftoff-crosscheck real` carried `full_output`. That gave an extra `EINVAL` candidate in scenes A and C. This is gap T12 of [`wp5-not-measured.md`](wp5-not-measured.md). The earlier record and its raw directory are not changed. This page adds a new measurement next to them.

The session followed sections 3, 8 and 9 of [`wp5-trial-runbook-x2.md`](wp5-trial-runbook-x2.md). Raw files: `wp5-trial-x2-rerun-2026-12-20/`. Verdicts: `verdicts.txt`.

**Weston: blocked by image, as on 2026-12-20.** The owner has made no decision on a temporary container (runbook §4), so no container was created. This rerun covers only the kernel column.

Tags used on this page:

- **observed 2026-12-20**: seen on the board in this session, board UTC 13:41:32 to 13:42:36.
- **read from source**.
- **inferred**.
- **not measured**.

This is portability evidence only. Nothing here counts toward M1, M2 or M3. No timing is claimed: the `*_ns` fields in the raw files are run context only.

## 1. Result (observed 2026-12-20)

- **Kernel `TEST_ONLY` on the advice: accepted in 6 of 6 scenes**, as on 2026-12-20. Every frame line shows `advise=accept`. The advice is the same as before: scene B puts the fullscreen view on plane 35, and the five other scenes compose into the target on plane 35.
- **The `EINVAL` candidate in scenes A and C is gone.** Each now has `advise_candidates=1 advise_checks=1 advise_refusals=-`, where the old rows had `2 / 2 / EINVAL`. `advise_blockers` is now `0:Static(FULL_OUTPUT)`, where it was `0:Backend`. The device side now blocks the window on plane 35 before any kernel check, just as the host table does. In the old rows the kernel refused it.
- **No kernel refusal in any scene.** `advise_refusals=-` and `engine_refusals=-` hold in all six rows.
- **The engine column in A and C changed** from `engine=reject:BackendRejected{candidates:1} engine_refusals=EINVAL` to `engine=reject:NoPlane{layer:0;reasons:OUTPUT|FULL_OUTPUT} engine_refusals=-`. The `plan=` field changed from `accept` to the same `NoPlane` reject. The engine's planner has no composition fallback, so with `full_output` it finds no plane for a window. This is a static refusal, not a kernel one (inferred from the line).
- **Blocker names now follow the host table** in D, E and F. In D and E, the device side names only `Static(FULL_OUTPUT)` where the host table prints `static, BLEND | FULL_OUTPUT` for the second view (§4). The candidate counts fell from 4 to 1 (D, E) and from 4 to 2 (F). Each scene still needs one `TEST_ONLY` check.
- **Scene B: unchanged**, field for field (timing aside).
- **Before and after: `x2-display-state.sh compare` printed `SAME`** (§5). The `/tmp` names after the run are the names before it: `.ICE-unix .X11-unix yakogl-kexec`.

## 2. Observed on the board (read-only look, observed 2026-12-20)

| Item | Value |
| --- | --- |
| Board date | 2026-12-20 (UTC), which is the date in this page's name |
| Kernel | `6.12.105-0-at` (the result header reads `Linux 6.12.105-0-at aarch64`); uid 0 over ssh |
| Display card | `card1`, driver `imx-drm`; `card1-HDMI-A-1` connected, enabled, On; `card1-LVDS-1` disconnected, disabled (`before/context.txt`) |
| Planes the harness saw | `device-outputs: 37`, `device-planes: 35,32` (header of each result file); equal to the xcheck's plane ids |
| `/dev/dri` holders | none (`/proc/*/fd` scan before the run) |
| Running containers | none; `slint-home-automation` exited 0, `slint-launcher` exited 143 (`before/podman-ps-a.txt`) |
| Other project's directory | `/tmp/yakogl-kexec` present; no kexec, yakogl, weston, seatd or liftoff process running (`pgrep`). Not touched |
| debugfs | not mounted (`debugfs-mounts 0`); not mounted by this session |
| `dmesg` line count | 425 before the run, 425 after the six runs and at the after snapshot |
| Weston | blocked by image; the version known from the image's dpkg status is Weston 14.0.2+imx-3 (from the 2026-12-20 record, not re-read here) |

## 3. Provenance and tools

- Repository commit: `c7ae2b6918b9` (tip of `main` when this item started). The board binary was built from it.
- Harness: `tools/liftoff-crosscheck` with commits `2c87df0a` ("carry full_output from xcheck plane lines") and `588d0244` ("the imx8mp profile (DriverProfile::Imx8mpLcdifv3)"). Each result header reads `# options: profile=Imx8mpLcdifv3 scaling=profile`. The 2026-12-20 rows were run under `profile generic`.
- Build: `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml` produced a static aarch64 musl ELF (`file`: "ELF 64-bit LSB executable, ARM aarch64, ... statically linked").
- Frame files:
  - Scenes A to D: the committed `crates/composition-fake/tests/data/trial-scenes/imx8mp-x2-{a-shm,b-egl-fullscreen,c-dmabuf,d-shm-terminal}.frames.xcheck`, which are `profile imx8mp` since commit `e42fa9c8`. The copies sent to the board were checked byte-equal with `cmp`, so they are not duplicated in the raw directory.
  - Scenes E and F: **converted copies** of the 2026-12-20 session's own files, in `frames/`. The conversion is the change `e42fa9c8` made to A to D: `profile generic edge=accept` became `profile imx8mp edge=accept`, and the trailing ` full_output=1` was removed from the plane 32 and plane 35 lines. Nothing else changed. The diffs against the old files are `frames/imx8mp-x2-e-two-windows.conversion.diff` and `frames/imx8mp-x2-f-fullscreen-window.conversion.diff`. The command was:

```sh
sed -e 's/^profile generic edge=accept$/profile imx8mp edge=accept/' -e 's/ full_output=1$//' \
  docs/wp5-trial-x2-2026-12-20/frames/imx8mp-x2-<e|f>-*.frames.xcheck > docs/wp5-trial-x2-rerun-2026-12-20/frames/<same name>
```

- Board commands. `<board>` is the only host placeholder, and every file sits flat under `/tmp` with the prefix `wp5x2r-`. `scripts/x2-board-cleanup.sh` removes only regular files, so no directory was made:

```sh
scp liftoff-crosscheck <board>:/tmp/wp5x2r-liftoff-crosscheck
scp <scene>.frames.xcheck <board>:/tmp/wp5x2r-<scene>.frames.xcheck      # six files
ssh <board> 'cd /tmp && ./wp5x2r-liftoff-crosscheck real wp5x2r-imx8mp-x2-<scene>.frames.xcheck --device /dev/dri/card1 --iterations 10 --out wp5x2r-<scene>.result.txt'   # exit 0, each of the six scenes
```

- Every check is `DRM_MODE_ATOMIC_TEST_ONLY`. Nothing was committed or shown (read from source, `tools/liftoff-crosscheck/README.md` "Real device"). The display was free, so nothing needed stopping.
- Buffers: as on 2026-12-20, the tool draws its own zero-filled linear dumb buffers of each scene's size and format, plus one XR24 linear 1920x1080 composition target. These are not Weston's or a client's Vivante buffers.
- `scripts/liftoff-board-run.sh` was not used: it needs the libliftoff `driver_real`, which is supplementary, so `liftoff=not-run`. This is the same choice as on 2026-12-20.
- Host advice at `c7ae2b6918b9` (`cargo run -q -p composition-fake --example trial_advise -- crates/composition-fake/tests/data/trial-scenes/imx8mp-x2.xcheck crates/composition-fake/tests/data/trial-scenes/imx8mp-x2-<scene>.scene`) prints the same advice column as the 2026-12-20 `advise/` tables. It is not kept again here.

## 4. Per scene: old and new verdict lines (observed 2026-12-20)

Each raw file is `test-only/<scene>.txt`. It holds the exit status, the tool's stdout, `result.txt` and stderr (empty in all six). The quoted lines are the frame lines with the `*_ns` fields removed. "old" is the 2026-12-20 record (`profile generic`, before `2c87df0a`). "new" is this rerun.

### 4.1 imx8mp-x2-a-shm

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|
| shm-window | blocked by image: no owner decision on a temporary container (observed 2026-12-20) | compose (blocker: static, FULL_OUTPUT); target on plane 35 | n/a | yes (observed): composed, target on plane 35 accepted at the first check |

```
old: frame 0 a-shm layers=1 alpha0=- advise=accept advise_placed=0/1 advise_planes=0:- advise_composed=0 advise_blockers=0:Backend advise_target=35 advise_candidates=2 advise_checks=2 advise_unmatched=0 advise_refusals=EINVAL advise_stable=1 plan=accept engine=reject:BackendRejected{candidates:1} engine_planes=- engine_refusals=EINVAL engine_stable=1 liftoff=not-run class=not-compared(no-liftoff)
new: frame 0 a-shm layers=1 alpha0=- advise=accept advise_placed=0/1 advise_planes=0:- advise_composed=0 advise_blockers=0:Static(FULL_OUTPUT) advise_target=35 advise_candidates=1 advise_checks=1 advise_unmatched=0 advise_refusals=- advise_stable=1 plan=reject:NoPlane{layer:0;reasons:OUTPUT|FULL_OUTPUT} engine=reject:NoPlane{layer:0;reasons:OUTPUT|FULL_OUTPUT} engine_planes=- engine_refusals=- engine_stable=1 liftoff=not-run class=not-compared(no-liftoff)
```

EINVAL candidate: **gone**.

### 4.2 imx8mp-x2-b-egl-fullscreen

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|
| egl-full | blocked by image: no owner decision on a temporary container (observed 2026-12-20) | plane 35 (zpos 0) | n/a | yes (observed) |

```
old: frame 0 b-egl-fullscreen layers=1 alpha0=- advise=accept advise_placed=1/1 advise_planes=0:35 advise_composed=- advise_blockers=- advise_target=- advise_candidates=1 advise_checks=1 advise_unmatched=0 advise_refusals=- advise_stable=1 plan=accept engine=accept engine_planes=0:35 engine_refusals=- engine_stable=1 liftoff=not-run class=not-compared(no-liftoff)
new: frame 0 b-egl-fullscreen layers=1 alpha0=- advise=accept advise_placed=1/1 advise_planes=0:35 advise_composed=- advise_blockers=- advise_target=- advise_candidates=1 advise_checks=1 advise_unmatched=0 advise_refusals=- advise_stable=1 plan=accept engine=accept engine_planes=0:35 engine_refusals=- engine_stable=1 liftoff=not-run class=not-compared(no-liftoff)
```

Identical.

### 4.3 imx8mp-x2-c-dmabuf

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|
| dmabuf-win | blocked by image: no owner decision on a temporary container (observed 2026-12-20) | compose (blocker: static, FULL_OUTPUT); target on plane 35 | n/a | yes (observed): composed, target on plane 35 accepted at the first check |

```
old: frame 0 c-dmabuf layers=1 alpha0=- advise=accept advise_placed=0/1 advise_planes=0:- advise_composed=0 advise_blockers=0:Backend advise_target=35 advise_candidates=2 advise_checks=2 advise_unmatched=0 advise_refusals=EINVAL advise_stable=1 plan=accept engine=reject:BackendRejected{candidates:1} engine_planes=- engine_refusals=EINVAL engine_stable=1 liftoff=not-run class=not-compared(no-liftoff)
new: frame 0 c-dmabuf layers=1 alpha0=- advise=accept advise_placed=0/1 advise_planes=0:- advise_composed=0 advise_blockers=0:Static(FULL_OUTPUT) advise_target=35 advise_candidates=1 advise_checks=1 advise_unmatched=0 advise_refusals=- advise_stable=1 plan=reject:NoPlane{layer:0;reasons:OUTPUT|FULL_OUTPUT} engine=reject:NoPlane{layer:0;reasons:OUTPUT|FULL_OUTPUT} engine_planes=- engine_refusals=- engine_stable=1 liftoff=not-run class=not-compared(no-liftoff)
```

EINVAL candidate: **gone**.

### 4.4 imx8mp-x2-d-shm-terminal

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|
| shm-window | blocked by image: no owner decision on a temporary container (observed 2026-12-20) | compose (blocker: static, FULL_OUTPUT); target on plane 35 | n/a | yes (observed): composed, target on plane 35 accepted |
| terminal | blocked by image: no owner decision on a temporary container (observed 2026-12-20) | compose (blocker: static, BLEND, FULL_OUTPUT); target on plane 35 | n/a | yes (observed): composed, target on plane 35 accepted |

```
old: frame 0 d-shm-terminal layers=2 alpha0=- advise=accept advise_placed=0/2 advise_planes=0:-,1:- advise_composed=0,1 advise_blockers=0:Combination,1:Combination advise_target=35 advise_candidates=4 advise_checks=1 advise_unmatched=0 advise_refusals=- advise_stable=1 plan=reject:NoPlane{layer:1;reasons:OUTPUT|IN_USE} engine=reject:NoPlane{layer:1;reasons:OUTPUT|IN_USE} engine_planes=- engine_refusals=- engine_stable=1 liftoff=not-run class=not-compared(no-liftoff)
new: frame 0 d-shm-terminal layers=2 alpha0=- advise=accept advise_placed=0/2 advise_planes=0:-,1:- advise_composed=0,1 advise_blockers=0:Static(FULL_OUTPUT),1:Static(FULL_OUTPUT) advise_target=35 advise_candidates=1 advise_checks=1 advise_unmatched=0 advise_refusals=- advise_stable=1 plan=reject:NoPlane{layer:1;reasons:OUTPUT|IN_USE} engine=reject:NoPlane{layer:1;reasons:OUTPUT|IN_USE} engine_planes=- engine_refusals=- engine_stable=1 liftoff=not-run class=not-compared(no-liftoff)
```

The table's blocker for `terminal` is the host table's (`BLEND | FULL_OUTPUT`, with `|` written as a comma here). The device-side line names only `Static(FULL_OUTPUT)` for layer 1. Whether the line's format prints a single blocker flag is **not measured**: `real.rs` was not read for this.

### 4.5 imx8mp-x2-e-two-windows

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|
| shm-window | blocked by image: no owner decision on a temporary container (observed 2026-12-20) | compose (blocker: static, FULL_OUTPUT); target on plane 35 | n/a | yes (observed): composed, target on plane 35 accepted |
| egl-window | blocked by image: no owner decision on a temporary container (observed 2026-12-20) | compose (blocker: static, BLEND, FULL_OUTPUT); target on plane 35 | n/a | yes (observed): composed, target on plane 35 accepted |

```
old: frame 0 e-two-windows layers=2 alpha0=- advise=accept advise_placed=0/2 advise_planes=0:-,1:- advise_composed=0,1 advise_blockers=0:Combination,1:Combination advise_target=35 advise_candidates=4 advise_checks=1 advise_unmatched=0 advise_refusals=- advise_stable=1 plan=reject:NoPlane{layer:1;reasons:OUTPUT|IN_USE} engine=reject:NoPlane{layer:1;reasons:OUTPUT|IN_USE} engine_planes=- engine_refusals=- engine_stable=1 liftoff=not-run class=not-compared(no-liftoff)
new: frame 0 e-two-windows layers=2 alpha0=- advise=accept advise_placed=0/2 advise_planes=0:-,1:- advise_composed=0,1 advise_blockers=0:Static(FULL_OUTPUT),1:Static(FULL_OUTPUT) advise_target=35 advise_candidates=1 advise_checks=1 advise_unmatched=0 advise_refusals=- advise_stable=1 plan=reject:NoPlane{layer:1;reasons:OUTPUT|IN_USE} engine=reject:NoPlane{layer:1;reasons:OUTPUT|IN_USE} engine_planes=- engine_refusals=- engine_stable=1 liftoff=not-run class=not-compared(no-liftoff)
```

Frame file: the converted copy (§3).

### 4.6 imx8mp-x2-f-fullscreen-window

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|
| egl-full | blocked by image: no owner decision on a temporary container (observed 2026-12-20) | compose (blocker: combination); target on plane 35 | n/a | yes (observed): composed, target on plane 35 accepted |
| shm-window | blocked by image: no owner decision on a temporary container (observed 2026-12-20) | compose (blocker: static, FULL_OUTPUT); target on plane 35 | n/a | yes (observed): composed, target on plane 35 accepted |

```
old: frame 0 f-fullscreen-window layers=2 alpha0=- advise=accept advise_placed=0/2 advise_planes=0:-,1:- advise_composed=0,1 advise_blockers=0:Combination,1:Combination advise_target=35 advise_candidates=4 advise_checks=1 advise_unmatched=0 advise_refusals=- advise_stable=1 plan=reject:NoPlane{layer:1;reasons:OUTPUT|IN_USE} engine=reject:NoPlane{layer:1;reasons:OUTPUT|IN_USE} engine_planes=- engine_refusals=- engine_stable=1 liftoff=not-run class=not-compared(no-liftoff)
new: frame 0 f-fullscreen-window layers=2 alpha0=- advise=accept advise_placed=0/2 advise_planes=0:-,1:- advise_composed=0,1 advise_blockers=0:Combination,1:Static(FULL_OUTPUT) advise_target=35 advise_candidates=2 advise_checks=1 advise_unmatched=0 advise_refusals=- advise_stable=1 plan=reject:NoPlane{layer:1;reasons:OUTPUT|IN_USE} engine=reject:NoPlane{layer:1;reasons:OUTPUT|IN_USE} engine_planes=- engine_refusals=- engine_stable=1 liftoff=not-run class=not-compared(no-liftoff)
```

Frame file: the converted copy (§3). The blockers now equal the host table: `combination` for `egl-full` and `static, FULL_OUTPUT` for `shm-window`.

### 4.7 Summary (observed 2026-12-20)

| scene | advice | TEST_ONLY old (2026-12-20) | TEST_ONLY new (rerun) | candidates / checks / refusals old → new |
|---|---|---|---|---|
| a-shm | compose, target 35 | accepted | accepted | 2 / 2 / EINVAL → 1 / 1 / - |
| b-egl-fullscreen | plane 35 | accepted | accepted | 1 / 1 / - → 1 / 1 / - |
| c-dmabuf | compose, target 35 | accepted | accepted | 2 / 2 / EINVAL → 1 / 1 / - |
| d-shm-terminal | compose, target 35 | accepted | accepted | 4 / 1 / - → 1 / 1 / - |
| e-two-windows | compose, target 35 | accepted | accepted | 4 / 1 / - → 1 / 1 / - |
| f-fullscreen-window | compose, target 35 | accepted | accepted | 4 / 1 / - → 2 / 1 / - |

Kernel `TEST_ONLY` on the advice is **accepted in 6 of 6 scenes**, with no refused candidate. There is no finding for the engine's capability data. The 2026-12-20 addendum (§10 there) predicted that A and C would show about `advise_candidates=1`, `advise_checks=1`, `advise_refusals=-`. That prediction is now observed.

## 5. Board state before and after (observed 2026-12-20)

The before snapshot was taken at board UTC about 13:41:40, before any file of the run was copied. The after snapshot was taken at about 13:42:30, after the cleanup. Both used the same commands. `x2-display-state.sh` was copied to `/tmp/wp5x2r-x2-display-state.sh`, run there, and removed with its output file `rm -f` in the same step, as on 2026-12-20:

```sh
ssh <board> 'sh /tmp/wp5x2r-x2-display-state.sh snapshot /tmp/wp5x2r-display-state.txt'
ssh <board> 'cat /tmp/wp5x2r-display-state.txt; rm -f /tmp/wp5x2r-display-state.txt /tmp/wp5x2r-x2-display-state.sh'
ssh <board> 'rc-status -a'
ssh <board> "podman ps -a --format '{{.Names}} {{.Image}} {{.State}} {{.ExitCode}} {{.ID}}'"
ssh <board> "podman images --format '{{.Repository}}:{{.Tag}} {{.ID}} {{.Size}}'"
ssh <board> 'podman volume ls'
ssh <board> 'ls -l --full-time /etc/atmark/containers/; sha256sum /etc/atmark/containers/*'
ssh <board> '<dmesg line count, ls -A /tmp, printk, debugfs mounts, drm.debug, card1 connector status/enabled/dpms>'
ssh <board> 'dmesg | tail -n 20' | sha256sum    # kept as a 16-hex prefix only
```

Cleanup (runbook §9.5), with the manifest `cleanup-manifest.txt` of the 25 `wp5x2r-*` paths listed on the board. The dry run printed `would remove 25, missing 0`. The real run is in `cleanup.txt`:

```
$ X2_SSH='ssh <board> --' sh scripts/x2-board-cleanup.sh -f cleanup-manifest.txt
...
x2-board-cleanup: removed 25, missing 0
exit=0
```

After it, `ls -A /tmp` printed `.ICE-unix .X11-unix yakogl-kexec`, the same as before. No `liftoff` process remained (`pgrep` exit 1). `/tmp/yakogl-kexec` is in neither the manifest nor the cleanup output.

The compare (`compare.txt`, run on the host on the fetched files):

```
$ sh scripts/x2-display-state.sh compare before/display-state.txt after/display-state.txt
SAME
exit=0
$ diff -u before/display-state.txt after/display-state.txt   -> exit=1, only "info uptime-seconds 17132" / "17184"
$ diff -u before/rc-status.txt after/rc-status.txt           -> exit=1, only the uptime counters:
-  armadillo-twin-agentd   [  started 04:45:27 (0) ]
+  armadillo-twin-agentd   [  started 04:46:19 (0) ]
-  networkmanager          [  started 04:45:27 (0) ]
+  networkmanager          [  started 04:46:19 (0) ]
$ diff -u before/podman-ps-a.txt after/podman-ps-a.txt       -> exit=0
$ diff -u before/podman-images.txt after/podman-images.txt   -> exit=0
$ diff -u before/podman-volumes.txt after/podman-volumes.txt -> exit=0
$ diff -u before/conf-dir.txt after/conf-dir.txt             -> exit=0
$ diff -u before/context.txt after/context.txt               -> exit=0
$ diff -u before/dmesg-tail.sha256 after/dmesg-tail.sha256   -> exit=0
```

The column spacing of the `rc-status` lines is shortened here. The full output is in `compare.txt`.

**Verdict: SAME.** The boot id, kernel, running containers (none), stopped containers with their exit codes and ids, images, volumes, container conf files (byte for byte), service states, `/tmp` names, `dmesg` line count (425), connectors, `printk`, `drm.debug` and debugfs (not mounted) are all the same before and after. `info uptime-seconds` is ignored by `compare`. The `rc-status` `started` columns are uptime counters (runbook §3: compare states, not times).

## 6. Display capture

Not captured. Nothing was shown: every check was `TEST_ONLY`, and Weston did not run. The KVM resource was not used.

## 7. Not measured

- Weston's plane assignment, the `same?` column, Weston's debug output, and `weston --version` inside the container. These stay blocked by image: there is no owner decision on a temporary container.
- The two DRM state dumps per scene. debugfs is not mounted, and mounting it needs an owner precondition (runbook 2.7). So there is no claim that the dumps agree or differ.
- Whether the scenes' buffers match real client buffers, and the libliftoff leg (`driver_real` was not built).
- Why the device-side line names a single blocker for the second view of D and E (`Static(FULL_OUTPUT)`), where the host table prints `static, BLEND | FULL_OUTPUT` (§4.4).
- Timing, power, image quality, and any picture.

## 8. What was not done

- No container created, started or stopped, and no image pulled, loaded or tagged.
- No package installed, no conf file or OpenRC service changed, and no debugfs mount.
- No non-`TEST_ONLY` commit.
- `/tmp/yakogl-kexec` was not touched.
- No change to tools, scripts, scenes, committed frame files, or to [`wp5-trial-x2-2026-12-20.md`](wp5-trial-x2-2026-12-20.md) and its directory.
- The console was not opened.

Every fetched file was passed through `scripts/redact-board-log.sh` and `scripts/redact-session-logs.sh` with `--host` and `--user`. Neither changed a line. `scripts/check-no-farm-ids.sh` printed `clean` for each file of the raw directory and for this page.

## 9. Structural check

```
$ sh scripts/check-wp5-trial-record.sh docs/wp5-trial-x2-rerun-2026-12-20.md
ok docs/wp5-trial-x2-rerun-2026-12-20.md
exit=0
```

The file name passes the checker's pattern, which reads `x2-rerun` as the board slug. The page passes in the blocked-by-image form with view tables: §4 tables with blocked compositor cells and `n/a` in `same?`, a look heading that names "observed", and §5 with `SAME`. `sh scripts/check-doc-tags.sh` on this page and `sh scripts/check-doc-links.sh` both exited 0.
