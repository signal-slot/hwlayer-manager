# Weston 12.0.5: how the DRM backend reports its plane assignment (source note)

Serves `docs/wp5-compositor-trial-plan.md` §5.A.3 and §5.D.2. Nothing here is observed on a board. Every timing is **not measured**.

## 0. Provenance of the source read

Read from upstream `https://gitlab.freedesktop.org/wayland/weston.git`, tag `12.0.5`, shallow-cloned into a scratch directory outside the repository on 2026-11-30 (nothing vendored). The clone reported that the tag is an annotated object and checked out commit `3d2cd9978c68c6338e902e9369266dbe8c4766c3`; its `meson.build:3` says `version: '12.0.5'`. All `file:line` references below are lines in that checkout, and each was re-checked by grep against commit `3d2cd99` on 2026-11-30 (read from source at that commit). Corrections in that pass: the `weston.man` range for `--debug` is 137-149, and the `zpos` write in `kms.c` is 1311-1317. Values tagged [inf] stay inferred.

An earlier draft of this note was read from NXP's `weston-imx-12.0.5` fork because the fetch had failed. This version replaces it. The line numbers differ by 15-50 lines, and the fork has some extra lines (for example an "underlay plane" assignment in the planner) that upstream does not. Whether the i.MX95 image runs upstream Weston or NXP's fork is **not known** (*inferred* risk): if it runs the fork, re-check the plane-line texts in §4 against the fork's `state-propose.c`.

Tags: **[src]** = read from the upstream source at the tag. **[inf]** = inferred. Paths are relative to the Weston root.

## 1. Debug scopes that matter for plane assignment

| Scope | Created at | What it carries | Tag |
|---|---|---|---|
| `drm-backend` | `libweston/backend-drm/drm.c:3741` (`weston_compositor_add_log_scope(compositor, "drm-backend", ...)`) | Every `drm_debug()` line: plane choice, atomic property values, test/commit markers. `drm_debug` is `weston_log_scope_printf((b)->debug, ...)`, `libweston/backend-drm/drm-internal.h:113-114`. | [src] |
| `scene-graph` | `libweston/compositor.c:8609` (callback `debug_scene_graph_cb`, `compositor.c:8442-8449`) | One-shot dump of outputs, layers and views. It does **not** say which plane a view got (§4). | [src] |
| `log` | `compositor/main.c:3966` | The ordinary Weston log (journal or `--log` file). | [src] |
| `proto` | `compositor/main.c:4076` | Wayland protocol dump; not about planes. | [src] |
| `timeline` | `libweston/compositor.c:8615` | Timeline event points; not about planes. | [src] |
| `libseat-debug` | `libweston/compositor.c:8621` | Not about planes. | [src] |
| `gl-renderer` | `libweston/renderer-gl/gl-renderer.c:3827` | Renderer messages; only relevant to what falls back to composition. | [src] |

`scene-graph` is one-shot: the callback prints the graph and calls `weston_log_subscription_complete()` (`compositor.c:8437-8449`, doc comment says "prints the current scene graph when bound, and then terminates the stream") [src]. `drm-backend` has no subscribe callback, so it streams while a subscription exists [src].

The assignment lines are therefore in **`drm-backend`**. `scene-graph` is useful only as the view list to match against.

## 2. How a scope is enabled

1. **Command line, to the log file or journal.** `-l`/`--logger-scopes=a,b` (help `compositor/main.c:708-710`, option table `main.c:3937`) subscribes the normal log subscriber to the named scopes via `weston_log_setup_scopes` (`main.c:3820-3830`) and `weston_log_subscribe_to_scopes` (`main.c:3846-3859`). If `-l` is not given, only `log` is subscribed (`main.c:3852-3855`) [src]. By default `drm-backend` output does not reach the log.
2. **Flight recorder, on by default.** `DEFAULT_FLIGHT_REC_SCOPES "log,drm-backend"` (`main.c:76`), size 5 MiB (`main.c:75`). Without `-f`/`--flight-rec-scopes` (`main.c:711`, table `3938`) the default is used (`main.c:3976-3977`), a recorder is created (`main.c:3979-3980`) and the startup log says `Flight recorder: enabled` (`main.c:3995`) [src]. It is an in-memory ring buffer (`libweston/weston-log-flight-rec.c`). Because a subscription exists, `weston_log_scope_is_enabled(drm-backend)` is true (`libweston/weston-log.c:721-727`; used as gate in `drm.c:825, 837` and inside `weston_log_scope_vprintf`, `weston-log.c:811`), so the plane lines are generated and kept without any option [src]. That a stock Weston therefore already holds plane decisions in memory is a reading of the code, not an observation [inf].
3. **Debug protocol.** `--debug` (boolean, `main.c:3936`; man page `man/weston.man:137-149`) calls `weston_compositor_enable_debug_protocol` (`main.c:4084`), which creates the `weston_debug_v1` global (`weston-log.c:491-510`). Documented as "disabled by default, and once enabled, cannot be disabled again" (`weston-log.c:484-488`). The `weston-debug` client (`clients/weston-debug.c`, built via `clients/meson.build:235`) takes `-l/--list`, `-a/--all-streams`, `-o FILE`, `-f FD` and stream names (`weston-debug.c:313-327`). The man page warns that it can block the compositor, leaks information and exposes the screenshooter, and "should not be used in production" (`weston.man:137-149`) [src].
4. **Dump the flight recorder.** `KEY_D` is registered as a debug binding when a recorder exists (`main.c:4090-4093`); its handler `flight_rec_key_binding_handler` (`main.c:3837-3843`) calls `weston_log_subscriber_display_flight_rec` (`weston-log-flight-rec.c:203-210`), which writes the ring buffer to the recorder's `FILE`, which is `stderr` (`weston-log-flight-rec.c:68, 181-210`) [src]. Debug bindings use the compositor's debug-key modifier; whether it is reachable on the target (keyboard present, shell not rebinding) is **not checked** [inf].

Scope selection has no `weston.ini` key: `logger-scopes` and `flight-rec-scopes` appear in `compositor/main.c` only in the help text and the option table (`main.c:708-711, 3937-3938`) [src for the grep; *inferred* that no ini key exists].

## 3. Restart or unit change?

| Goal | Restart / changed unit? | Tag |
|---|---|---|
| Read `drm-backend` lines already held by the default flight recorder | No option change. Needs a way to trigger the dump (KEY_D binding; no other trigger was found in `main.c`). | [src] mechanism; usability on the board [inf] |
| `-l drm-backend,log` to a log file | **Yes**: command-line option, no run-time switch. | [src] |
| `weston-debug drm-backend` or `weston-debug scene-graph` against the running Weston | **Only if `--debug` is already on.** Otherwise there is no `weston_debug_v1` global and it needs a restart with the flag, i.e. a changed unit. With `--debug` on, subscribing and unsubscribing is live (enabled = subscription list non-empty, `weston-log.c:721-727`). | [src] |
| Second Weston started by hand with `--debug` or `-l` | No change to the system unit; own `XDG_RUNTIME_DIR` and config under `/tmp`. But it needs a DRM master or lease while the first Weston holds the device, so it is not possible on the same device without one. Whether the image allows it is not known. | [inf] |

Not readable from source: whether the image's unit or `weston.ini` already passes `--debug`, `-l` or `-f` (*not observed*).

## 4. What a plane-assignment line contains

All go to `drm-backend` through `drm_debug`; tabs show nesting. `%p` is the `struct weston_view` pointer; `%lu`/`%d` are KMS object ids.

**Strategy per output (`libweston/backend-drm/state-propose.c`, in `drm_assign_planes`, lines 978-1075):**

- `[repaint] preparing state for output %s (%lu)` (978), `[repaint] trying planes-only build state` (982), `[repaint] could not build planes-only state, trying mixed` (985), `[state] no overlay plane support` (993), `[repaint] could not build state with planes, trying renderer-only` (1000), and `[repaint] Using %s composition` (1018-1019) with the mode name from `drm_propose_state_mode_to_string` [src].

**Per view while proposing (`drm_output_propose_state`):**

- `[view] evaluating view %p for output %s (%lu)` (766); `[view] ignoring view %p ...` (775, 782, 801); `[view] not assigning view %p to plane (<reason>)` (811-863), for example `(on multiple outputs)` at 811 [src].
- Candidate walk (`drm_output_prepare_plane_view`): `[plane] not trying plane %d: another view already assigned` (581), `... plane-alpha not supported` (589), `... plane's minimum zpos (N) above current lowest zpos (M)` (596), `[plane] plane %d picked from candidate list, type: %s` (631), **`[view] view %p has been placed to %s plane with computed zpos %u`** (644) [src].
- Incremental kernel test: `[view] not placing view %p on plane %lu: atomic test failed` (`state-propose.c:130`), else `[view] provisionally placing view %p on plane %lu` (136). In planes-only mode there is **no** per-view test ("we just hope it'll work", `state-propose.c:126-128`) [src].
- Mixed mode: `[state] using renderer FB ID %lu for mixed mode` (737), `[state] scanout will use for zpos %u` (741), `[plane] started with zpos %u` (875), `[plane] next zpos to use %u` (889) [src].

**Final per view, after the state is chosen (`drm_assign_planes`):** **`[repaint] view %p on <primary|overlay|cursor> plane %lu`** (`state-propose.c:1067-1069`, name from `plane_type_enums[...]`) or **`[repaint] view %p using renderer composition`** (1072-1073) [src]. This is the one line per view that names the final plane id. The `%p` is the same view pointer the scene graph prints for each view (`View %d (role %s, PID %d, surface ID %u, %s, %p):`, `compositor.c:8266`), so the two can be matched by pointer [inf: same type of pointer, not checked on a log].

**Per commit (`libweston/backend-drm/kms.c`):**

- `[atomic] testing|applying output %lu (%s) state` (`kms.c:1168-1169`), word chosen by `DRM_MODE_ATOMIC_TEST_ONLY` [src].
- `[PLANE:%lu] FORMAT: %s` with the DRM fourcc name or `UNKNOWN` (`kms.c:1297`); a scanout-time variant `[CRTC:%u, PLANE:%u] FORMAT: %s` (`kms.c:875`) [src].
- One line per property written: `[PLANE:%lu] <prop id> (<name>) -> <value> (0x<hex>)` (`kms.c:1004`); `[CRTC:%lu]` (930) and `[CONN:%lu]` (983) equivalents. `zpos` is written only when `zpos_min != zpos_max` (`kms.c:1311-1317`) [src].
- `[atomic] drmModeAtomicCommit` (`kms.c:1482`), `... (no tear fallback)` (1488). A test commit and a real commit print the same marker; `drm_pending_state_test` (`kms.c:1543`) hands the kernel result to the caller without logging it, so the TEST_ONLY verdict is not in the log except by what follows [src; the consequence is inferred]. A failed real commit logs `atomic: couldn't commit new state: %s` through the `log` scope (`kms.c:1505`) [src].
- Start-up capability lines `[plane] %s plane %d, zpos_min %u, zpos_max %u` (`drm.c:109, 126, 143`) and `[drm-backend] zpos property not found` (`drm.c:91`) [src].

**Scene graph** (`weston_compositor_print_scene_graph`, `compositor.c:8355`): `Weston scene graph at <sec>.<nsec>:` (8370), `Output %d (%s):` with position, mode, repaint status (8377), `Layer %d (pos 0x%lx):` (8410), per view the `View ...` line (8266), position, opacity (`[fully opaque]` etc., 8287) and buffer details (`debug_scene_view_print_buffer`, 8186, called at 8316) [src]. It is also printed into `drm-backend` at the start of each repaint when that scope is enabled (`drm.c:825-830`, with `[repaint] Beginning repaint; pending_state %p`) [src].

What the log does **not** contain: no wall-clock timestamp per `drm_debug` line (the file subscriber writes the data as given, `weston-log-file.c:50-54`; only the scene graph carries `at <sec>.<nsec>`), no TEST_ONLY errno, no modifier, and no buffer format other than the plane `FORMAT:` line [src for the lines read; *inferred* for "never"]. Per-line timing from this log is **not measured** and cannot be derived without the scene-graph stamps.

## 5. Meaning under the trial's §7 rules

§7 of the plan: no changed unit, nothing installed, no persistent compositor configuration, files only under `/tmp` on the board.

1. **`-l`/`--logger-scopes` and `--debug` on the running Weston are a changed unit** and are forbidden [inf: §7 applied to §3]. The plan's wording in §5.D.2 ("starting Weston with extra options needs a changed unit") is **confirmed by the source**: neither has a `weston.ini` key or run-time switch [src].
2. **The flight recorder is the one source that needs no changed unit**, if the stock Weston runs with default options: `drm-backend` is in the default scopes, so plane decisions are already held in memory [src]. Open points are about the board, **not observed**: (a) whether the unit passes `-f` and changes the scopes, (b) whether the KEY_D binding can be sent without a local keyboard, (c) whether the dump to `stderr` lands in a journal that can be read read-only. A read-only step-1 look (unit text and process arguments, no change) decides it; record "flight recorder usable" or "blocked by image".
3. **A hand-started second Weston** with `--debug`/`-l` fits §7 in form but needs its own DRM master or lease and so conflicts with the running one on the same device [inf].
4. Whichever route is used, `[repaint] view %p on <type> plane %lu` names plane id and type per view, so it can feed the §4 table without the debugfs dump. It does not replace the kernel's state dump as an independent check: Weston logs its intent, and the commit may fail afterwards (`kms.c:1505`) [src + inference].
5. Nothing is observed on a board. All timings: **not measured**.

## 6. Rows for files other plans own (not changed here)

- `docs/wp5-compositor-trial-plan.md` §5.A.3 / §5.D.2: replace "were not read" with a pointer to this note; the flight recorder (`log,drm-backend` by default) is the no-unit-change source, `-l`/`--debug` need a restart; the fork-versus-upstream question for the image stays open.
- `docs/open-issues.md`: open item "does the i.MX95 Weston run upstream 12.0.5 or NXP's fork; does its unit pass `-f`/`-l`/`--debug`".
