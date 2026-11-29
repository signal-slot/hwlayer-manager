# Weston 12.0.5: how the DRM backend reports its plane assignment (source note)

Serves `docs/wp5-compositor-trial-plan.md` §5.A.3 and §5.D.2. Nothing here is observed on a board. Every timing is **not measured**.

## 0. Provenance of the source read (read this first)

The task asked for upstream `gitlab.freedesktop.org/wayland/weston` at tag `12.0.5`. **That fetch was not possible in this run**: the sandbox refused every network command (`git clone`, `curl`) as needing approval, and nobody could grant it. Nothing was vendored.

What was read instead: a checkout that already existed in the project's dependency cache, the **NXP `weston-imx-12.0.5` branch** (`meson.build` says `version: '12.0.5'`; branch name `weston-imx-12.0.5`; checked out at the tip of that branch). This is NXP's i.MX fork based on the 12.0.5 line, **not** the upstream tag. It is the closer match to the i.MX95 image's Weston if that image uses NXP's fork (not known, *inferred*), but it is not what the task named.

Consequences, all *inferred*:

- Every `file:line` below is a line in that NXP branch. Lines in the upstream tag may differ where NXP patches touch the same files. The scope names, option names and message texts are very likely identical, because the debug/log framework and `libweston/backend-drm/state-propose.c` logic are upstream code, but this was not checked against upstream.
- **Follow-up for a later item**: re-read the same files at upstream tag `12.0.5` (with network access) and diff the line numbers and message strings against §§1-5 below. Until then, treat the line numbers as "NXP branch", not "tag 12.0.5".

Tags: **[src]** = read from source (in the NXP tree above). **[inf]** = inferred.

## 1. Debug scopes that matter for plane assignment

| Scope | Where it is created | What it carries | Tag |
|---|---|---|---|
| `drm-backend` | `libweston/backend-drm/drm.c:3990` (`weston_compositor_add_log_scope(compositor, "drm-backend", "Debug messages from DRM/KMS backend\n", NULL, NULL, NULL)`) | All `drm_debug()` lines: plane choice, atomic property values, TEST_ONLY/commit markers. `drm_debug` is a macro over `weston_log_scope_printf((b)->debug, ...)` at `drm-internal.h:119-120`. | [src] |
| `scene-graph` | `libweston/compositor.c:8590` (`"Scene graph details\n"`, callback `debug_scene_graph_cb`) | One-shot dump: outputs, layers, views. It does **not** say which plane a view got. See §4. | [src] |
| `log` | `compositor/main.c:4029` | The ordinary Weston log (what goes to the journal or `--log` file). | [src] |
| `proto` | `compositor/main.c:4139` | Wayland protocol dump. Not about planes. | [src] |
| `timeline` | `libweston/compositor.c:8596` | Timeline event points. Not about planes. | [src] |
| `libseat-debug` | `libweston/compositor.c:8602` | Not about planes. | [src] |
| `gl-renderer` | `libweston/renderer-gl/gl-renderer.c:3896` | Renderer messages; relevant only to what falls back to composition. | [src] |

`scene-graph` is a one-shot scope: `debug_scene_graph_cb` (`compositor.c:8423-8431`) prints once at subscribe time and calls `weston_log_subscription_complete()` [src]. `drm-backend` has no subscribe callback, so it streams for as long as a subscription exists [src].

The assignment lines are therefore in **`drm-backend`**, not in `scene-graph`. `scene-graph` is only useful as the view list to match against (see §4).

## 2. How a scope is enabled

Three ways exist in `compositor/main.c`, plus the debug client.

1. **Command line, to the log file or journal.** `-l`/`--logger-scopes=a,b` (`main.c:708-710` help, option table `main.c:4000`) subscribes the normal log subscriber to the named scopes via `weston_log_setup_scopes` (`main.c:3870-3884`) and `weston_log_subscribe_to_scopes` (`main.c:3897-3910`). If `-l` is **not** given, only `log` is subscribed (`main.c:3906`) [src]. So by default, `drm-backend` output does not reach the log.
2. **Flight recorder, on by default.** `DEFAULT_FLIGHT_REC_SCOPES "log,drm-backend"` (`main.c:76`); size `DEFAULT_FLIGHT_REC_SIZE` 5 MiB (`main.c:75`). When `-f`/`--flight-rec-scopes` is not given, the default is used (`main.c:4039-4040`) and a flight recorder is created (`main.c:4042-4043`); startup logs `Flight recorder: enabled` (`main.c:4058`) [src]. The recorder is an in-memory ring buffer (`weston-log-flight-rec.c`). **A subscription exists, so `weston_log_scope_is_enabled(drm-backend)` is true and the `drm_debug` lines are generated and kept in memory without any option** [src for the mechanism; the consequence that a stock Weston 12.0.5 already records plane decisions is *inferred* from reading, not observed].
3. **Debug protocol.** `--debug` (boolean, `main.c:3999`; man page `man/weston.man:137-146`) calls `weston_compositor_enable_debug_protocol` (`main.c:4146-4147`), which creates the `weston_debug_v1` global (`libweston/weston-log.c:491-510`). It cannot be disabled again once on (`weston-log.c` doc above line 491) [src]. The `weston-debug` client (`clients/weston-debug.c`, built by `clients/meson.build:235`) takes `-l/--list`, `-a/--all-streams`, `-o FILE`, `-f FD`, plus stream names (`weston-debug.c:312-327`) [src]. The man page warns the protocol exposes sensitive data and the screenshooter, and "should not be used in production" (`weston.man:140-148`) [src].
4. **Dump the flight recorder.** The key binding `KEY_D` registered as a *debug binding* (`main.c:4153-4156`) calls `weston_log_subscriber_display_flight_rec` (`main.c:3888-3894`), which writes the ring buffer to its `FILE`, default `stderr` (`weston-log-flight-rec.c:68, 181-210`) [src]. Debug bindings need the compositor's debug-key modifier mechanism; whether that is usable on the target is *inferred* to depend on a keyboard being present and the shell not rebinding it, not checked.

`weston.ini` is not read for scope selection: `logger-scopes` and `flight-rec-scopes` appear only in the command-line option table (`main.c:4000-4001`). A grep of `compositor/main.c` for `logger-scopes` and `flight-rec-scopes` finds only the help text and the option table [src, from the grep; *inferred* that no ini key exists in this branch].

## 3. Restart or unit change?

| Goal | Needs restart / changed unit? | Tag |
|---|---|---|
| Read `drm-backend` lines already kept by the default flight recorder | **No** option change. Needs a way to trigger the dump (KEY_D debug binding, or a debugger/core dump of the ring buffer, `weston-log-flight-rec.c:49-54` doc comment). | [src] mechanism; usability on the board [inf] |
| `-l drm-backend,log` to a log file | **Yes.** Command-line option; no run-time switch. A running Weston cannot be given it. | [src] |
| `weston-debug drm-backend` against the running Weston | **Only if `--debug` is already on.** If the running instance was not started with `--debug`, no `weston_debug_v1` global exists, so it needs a restart with the flag = a changed unit. Once `--debug` is on, subscribing and unsubscribing is live, no restart (`weston_log_scope_is_enabled` is "subscription list non-empty", `weston-log.c:721-727`). | [src] |
| `weston-debug scene-graph` | Same as the row above. | [src] |
| Second Weston instance started by hand with `--debug` or `-l` | No change to the system's unit; own `XDG_RUNTIME_DIR` and config under `/tmp`. But a second DRM master on the same device cannot start while the first holds it, so this is only possible with a lease or another device. Whether that is possible on the image is not known. | [inf] |

Not read: whether the image's unit or `weston.ini` already passes `--debug` or `-l`. That is a fact about the board, not the source (*not observed*).

## 4. What a plane-assignment line contains

All of these go to `drm-backend` via `drm_debug`; `\t` indentation shows nesting. Quoted formats are the C format strings. `%p` is the `weston_view` pointer, `%lu`/`%d` is the KMS object id.

**Per repaint, per view (state-propose.c, `drm_output_propose_state`, `state-propose.c:668`):**

- `[view] evaluating view %p for ...` (`state-propose.c:781`), then `[view] ignoring view %p ...` (`794, 801, 820`) and `[view] not assigning view %p to plane (<reason>)` (`830-860, 883`) with a reason text, then `[view] assign view %p to underlay plane` (`872`) [src].
- Candidate walk, `drm_output_prepare_plane_view` (`state-propose.c:~575-640`): `[plane] not trying plane %d: another view already assigned` (587), `... plane-alpha not supported` (595), `... plane's minimum zpos (N) above current lowest zpos (M)` (602), `[plane] plane %d picked from candidate list, type: %s` (624), `[view] view %p has been placed to %s plane with computed zpos %u` (637) [src].
- Incremental TEST_ONLY result: `[view] not placing view %p on plane %lu: atomic test failed` (`state-propose.c:135`), or `[view] provisionally placing view %p on plane %lu` (141). In planes-only mode there is **no** per-view test ("we just hope it'll work", `state-propose.c:131-133`) [src].
- Mixed-mode summary: `[state] using renderer FB ID %lu for mixed mode` (752), `[state] scanout will use for zpos %u` (756) [src].
- Final per-view line after the state is chosen, `drm_assign_planes` (`state-propose.c:986`): **`[repaint] view %p on <primary|overlay|cursor> plane %lu`** or **`[repaint] view %p using renderer composition`** (`state-propose.c:1090-1096`, via `plane_type_enums[...].name`) [src]. This is the one line per view that names the final plane id. The pointer `%p` is the same one the `scene-graph` dump prints for each view, so the two are matched by pointer (*inferred*: both use `%p` of the same `struct weston_view`; not checked on a log).
- Strategy markers: `[repaint] trying planes-only build state` and `[repaint] could not build planes-only state, trying mixed` (`state-propose.c:1005-1010`) [src].

**Per commit (kms.c):**

- `[atomic] testing|applying output %lu (%s) state` (`kms.c:1201-1202`) with the TEST_ONLY flag deciding the word [src].
- `[PLANE:%lu] FORMAT: %s` with the DRM fourcc name, or `UNKNOWN` (`kms.c:1350`) [src].
- One line per property written, `[PLANE:%lu] <prop id> (<name>) -> <value> (0x<hex>)` (`kms.c:999-1001` in `plane_add_prop`); `[CRTC:%lu]` and `[CONN:%lu]` equivalents (`kms.c:925, 978`). Property names include `FB_ID`, `CRTC_ID`, `SRC_*`, `CRTC_*`, `zpos` (written only when the plane's `zpos_min != zpos_max`, `kms.c:1364-1366`) [src].
- `[atomic] drmModeAtomicCommit` after each commit or test (`kms.c:1552`), `... (no tear fallback)` (1558) [src]. Note that a test commit and a real commit print the same marker; the TEST_ONLY verdict is not printed by this line, only success or failure is implied by the following lines (*inferred*; `drm_pending_state_test` at `kms.c:1618` returns the kernel result to the caller without logging it).
- Plane capability lines at start-up: `[plane] <type> plane %d, zpos_min %u, zpos_max %u` (`drm.c:112, 129, 146`) and `[drm-backend] zpos property not found` (`drm.c:94`) [src]. These show the zpos range the planner works from.

**Scene graph** (`weston_compositor_print_scene_graph`, `compositor.c:8336`): `Weston scene graph at <sec.nsec>:`, `Output %d (%s):` with position, mode and repaint status, `Layer %d (pos 0x%lx):`, then per view `View %d (role %s, PID %d, surface ID %u, <label>, %p):` with position, opacity (`compositor.c:8247, 8263-8275`) and buffer details from `debug_scene_view_print_buffer` (`8167`) [src]. It is also printed into `drm-backend` at the start of each repaint when that scope is enabled (`drm.c:863-868, 875-880`) [src]. So `drm-backend` alone gives scene graph plus decisions per repaint.

What a line does **not** contain: no wall-clock timestamp per `drm_debug` line (the file subscriber writes data as given, `weston-log-file.c:50-54`; only `scene-graph` carries its own `at <sec.nsec>`), no TEST_ONLY errno, no pixel format of the **view's buffer** other than the plane `FORMAT:` line, and no modifier [src for the absence in the lines read; *inferred* for "never"]. Per-line timing from this log is therefore **not measured** and cannot be derived from it without the scene-graph stamps.

## 5. Meaning under the trial's §7 rules

Rules of `docs/wp5-compositor-trial-plan.md` §7: no changed unit, nothing installed, no persistent compositor configuration, files only under `/tmp` on the board.

1. **Enabling anything that needs `-l`/`--logger-scopes` or `--debug` on the running Weston is a changed unit** and is forbidden. [inf: applying §7 to §3.] The plan's wording in §5.D.2 ("starting Weston with extra options needs a changed unit") is **confirmed by the source** for `-l` and `--debug`: neither has an `weston.ini` key or run-time switch in this branch [src].
2. **The flight recorder is the one source that needs no changed unit** if the stock Weston runs with default options: `drm-backend` is in the default flight-recorder scopes, so the plane decisions are already being recorded in memory [src]. The open points are about the board, not the source: (a) whether the image's unit passes `-f` and so changes the scopes, (b) whether the dump key binding is reachable without a keyboard (KVM/serial input), and (c) whether the dump to `stderr` ends up in the journal of the running unit, which is then readable read-only. All three are *not observed*. This needs to be a step 1 read-only look (`ps`/unit text, no change) on the board, then record "flight recorder usable" or "blocked by image".
3. **A second hand-started Weston** with `--debug`/`-l`, its own `XDG_RUNTIME_DIR` and config under `/tmp`, is allowed by §7 in form, but needs its own DRM master or lease, so it conflicts with the running one on the same device. [inf]
4. Whichever route is used, the DRM backend's own text names the **plane id and type per view** (`[repaint] view %p on <type> plane %lu`), so it can feed the §4 table without the debugfs state dump. It does not replace the kernel's state dump as an independent check, because Weston logs its own intent before the commit and the commit may fail afterward (`kms.c:1552-1575`, `weston_log("atomic: couldn't commit new state ...")`) [src, plus inference on independence].
5. Nothing in this note is observed on a board. No timing is claimed: all **not measured**.

## 6. Rows for files other plans own (not changed here)

- `docs/wp5-compositor-trial-plan.md` §5.D.2 / §5.A.3: replace "were not read" with a pointer to this note, state that the flight recorder (`log,drm-backend` by default) is the no-unit-change source, and `-l`/`--debug` need a restart. Re-read at upstream `12.0.5` first (§0).
- `docs/open-issues.md`: open item "Weston plane-assignment debug source at upstream 12.0.5 (line numbers and strings re-check)".
