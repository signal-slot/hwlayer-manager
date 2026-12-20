# STM32MP257: can the Weston `drm-backend` debug scope be had on the stock image?

Date of reading: 2026-12-20. **Desk read. No board was touched, nothing was run.** Every claim is tagged **read from source** (stated by the named file at the named tag) or **inferred** (a conclusion drawn from rows named in the row). Nothing here is a measurement.

Sources, shallow clones of `https://gitlab.freedesktop.org/wayland/weston.git` into the dependency cache:

| Tag | Commit | Why this tag |
|---|---|---|
| `13.0.1` | `fad928ca37beb3bdf70f33bcfcb12149e4da217d` (`meson.build:3` says `13.0.1`) | ST `openstlinux-6.6-yocto-scarthgap-mpu-v26.06.10` ships `weston_13.0.1.bbappend`; the board runs kernel 6.6.129, which matches this line (`stm32mp257-weston-plane-use-source.md` S1 and caveats) |
| `15.0.0` | `c9c305121cfb3427182eaf3761961094b1196b99` (`meson.build` `version: '15.0.0'`) | ST `openstlinux-6.18-yocto-wrynose-mpu-v26.11.06` ships `weston_15.0.0.bbappend` |

The board's Weston version is **not known yet** (`stm32mp257-weston-plane-use-source.md`: "The version on the board is not read"; `board-regression-stm32mp257f-dk-2026-12-15.md` names the units, not the version). So both tags are read; 13.0.1 is the likely one. Cites are `13.0.1:file:line` / `15.0.0:file:line`. Note the frontend moved: `compositor/main.c` in 13.0.1 is `frontend/main.c` in 15.0.0. ST's own patches were not read (names only, none touches logging, per `stm32mp257-weston-plane-use-source.md` S2), so "unpatched upstream" is assumed throughout (inferred).

## Verdict (what a board session does)

| Question | Answer |
|---|---|
| (b) Can a running Weston started **without** `--debug` give the `drm-backend` scope through the `weston-debug` client? | **NO.** Without `--debug` the `weston_debug_v1` global does not exist, so the client has nothing to bind. There is no run-time switch and no `weston.ini` key. Same on 13.0.1 and 15.0.0 (read from source, §2, §3). |
| (c) Does a drop-in or environment change that adds the flag count as an image change? | **YES.** The trial plan forbids any change to units and says extra Weston options "need a changed unit" (`docs/wp5-compositor-trial-plan.md` §7, line 141, and §5.D.2, line 113; line 156 says to record "blocked by image"). `OPTARGS` in `/etc/default/weston` is a config change of the same kind (inferred). A systemd drop-in, a changed `/etc/default/weston` and a changed `weston.ini` all count. |
| Is there any no-change source of the plane lines? | **13.0.1 only, and unconfirmed:** the flight recorder subscribes to `drm-backend` by default and is dumped to the unit's stderr by the debug key binding. **15.0.0: no**, its code default is `log` only. See §4. |

**Board session, in order. Stop at the first step that answers.**

1. Read the version and the command line first, read-only: `weston --version`; `systemctl cat weston-graphical-session.service`; `cat /etc/default/weston`; `tr '\0' ' ' < /proc/$(pgrep -o -x weston)/cmdline` (the last shows whether `--debug`, `-l`, `-f` or `-d` is already there). Also `command -v weston-debug`. (inferred as the way to observe; the facts they would show are not known.)
2. **If the cmdline already has `--debug`** (stock image doing it already; not expected): run the sequence in §5a.
3. **If it has not** (expected): the scope **cannot** be read from the running Weston. Do not add a drop-in. Then:
   - **If the version is 13.0.1** and the board has a keyboard on the seat: optionally try the flight-recorder dump (§5b). It is a bonus, not a requirement; whether the debug key reaches the seat is not known.
   - **Otherwise record**, in the trial record's "Weston's own assignment" cell: `not measured: the Weston drm-backend debug scope needs --debug (or -l) at start; the stock unit does not pass it; adding it is a unit change forbidden by wp5-compositor-trial-plan.md §7`. The Weston-versus-advise comparison then rests on the debugfs `state` dumps (two per scene) and the kernel `TEST_ONLY` verdicts only.
4. A hand-started second Weston with `--debug` is a different instance, not the stock session. It is possible only with the stock Weston stopped (display-guard) and a throwaway config, and its result must be labelled "second instance, not the stock unit" (§5c; inferred, an owner decision, not part of the stock trial).

## 1. Where the scope is created and when it emits

| Fact | Where | Tag |
|---|---|---|
| The DRM backend creates the scope `drm-backend` when the backend is created | `13.0.1:libweston/backend-drm/drm.c:3907` (`weston_compositor_add_log_scope(compositor, "drm-backend", ...)`); `15.0.0:libweston/backend-drm/drm.c:4597` | read from source |
| Plane-assignment lines are printed only while the scope has a subscriber (`weston_log_scope_is_enabled` = subscription list not empty); the repaint code gates its scene-graph print on the same test | `13.0.1:libweston/weston-log.c:721` (is_enabled), `:811` (checked inside the scope printf), `drm.c:825, 837`; `15.0.0:libweston/weston-log.c:780-786`, `drm.c:904, 916` | read from source |
| So with no subscriber nothing is formatted; **a subscription must exist before the repaint of interest** | same rows | inferred from the two rows above |

The message formats are those listed in `docs/weston-plane-debug-source.md` (read from 12.0.5) and `docs/weston-14.0.2-state-propose-delta.md`; 13.0.1 and 15.0.0 strings were **not** re-read here, so `scripts/weston-debug-planes-parse.py` may report unrecognised lines on them (its README says so). Not checked.

## 2. (a) How the scope gets enabled

| Mechanism | What it does | Where | Tag |
|---|---|---|---|
| `--debug` (boolean command-line option) | calls `weston_compositor_enable_debug_protocol`, which creates the `weston_debug_v1` Wayland global (`wl_global_create`, version 1) and prints the stderr line "WARNING: debug protocol has been enabled..."; also adds the screenshot authority (15.0.0 also arms the surface fps counter). "The debug extension is disabled by default, and once enabled, cannot be disabled again." | 13.0.1: option `compositor/main.c:4081`, call `:4232-4237`, function `libweston/weston-log.c:475-512`. 15.0.0: option `frontend/main.c:5354`, call `:5511-5518`, function `libweston/weston-log.c:491-532` | read from source |
| `-d`/`--debug-scopes=a,b` | **15.0.0 only.** Restricts which scopes the global advertises; empty list means all scopes ("By default, --debug would advertise all scopes"). `weston_log_scope_to_be_advertised` returns true when the list is empty. 13.0.1 has no such option and advertises everything | 15.0.0: `frontend/main.c:735-739, 5355, 5226-5242, 5260-5261`; `libweston/weston-log.c:542-555`. 13.0.1: no `debug-scopes` in the option table `compositor/main.c:4066-4084` | read from source |
| `-l`/`--logger-scopes=a,b` | subscribes the **log-file/stderr** subscriber to the named scopes (`weston_log_setup_scopes`, `strtok` on commas). If `-l` is not given, only `log` is subscribed | 13.0.1: `compositor/main.c:706-708, 3961-3975, 3987-3998, 4082`; 15.0.0: `frontend/main.c:741-743, 5258-5268, 5356` | read from source |
| `--log=FILE` | where the log subscriber writes (`weston_log_file_open`); without it the log goes to stderr, which under systemd is the journal | 13.0.1: `compositor/main.c:701, 4075, 4116`; 15.0.0: `frontend/main.c:733, 5348, 5389` | read from source (option); the journal part is inferred |
| `-f`/`--flight-rec-scopes=a,b` | scopes for the in-memory flight recorder. **Default differs by tag:** 13.0.1 `DEFAULT_FLIGHT_REC_SCOPES "log,drm-backend"`; 15.0.0 `"log"` (the 15.0.0 man page still says "'log' and 'drm-backend'", so the code, not the man page, is used here). An empty value disables the recorder. Size 5 MiB | 13.0.1: `compositor/main.c:76-77, 4123-4128`; man `man/weston.man:152-157`. 15.0.0: `frontend/main.c:79-80, 5396-5400`; man `man/weston.man:177-181` | read from source |
| `weston.ini` | **No key** for debug, logger scopes, flight-recorder scopes or debug scopes was found. The only debug-flavoured `[core]` key read in the frontend is `wait-for-debugger` (not a scope switch) | 13.0.1: `compositor/main.c:4190-4196`; 15.0.0: `frontend/main.c:5470-5474`; searched for `debug`/`log` in the config getters of both files | read from source (grep of the frontend files); "no key exists anywhere" is inferred from that grep |
| `WESTON_DEBUG` environment variable | **Not read by Weston.** No occurrence of `WESTON_DEBUG` in either tree (searched `*.c`, `*.h`, `*.md`, `*.man`, `*.build`). The frontend's only `getenv` uses in 13.0.1 are `XDG_RUNTIME_DIR`, `WAYLAND_DISPLAY`, `WAYLAND_SOCKET`, `DISPLAY`, `WAYLAND_SERVER_SOCKET` | whole-tree grep at both tags; `13.0.1:compositor/main.c:628, 1202-1204, 4291` | read from source (absence by grep; the `getenv` list for 15.0.0 was not enumerated) |

So a debug scope reaches a reader in one of three ways: (1) `weston-debug` client over `--debug`; (2) `-l`/`--log` to the log file or journal; (3) the flight recorder, dumped by hand (§4). All three except the 13.0.1 flight-recorder default need a start-time flag.

## 3. (b) A running Weston started without `--debug`: why NO

1. Without `--debug`, `weston_compositor_enable_debug_protocol` is never called, so `log_ctx->global` stays NULL (`13.0.1:libweston/weston-log.c:491-512, 520-523` where `is_debug_protocol_enabled` is `global != NULL`; `15.0.0:libweston/weston-log.c:507-538`) — read from source.
2. The `weston-debug` client connects with `wl_display_connect(NULL)` and works only through that global (`clients/weston-debug.c:435` in both tags; its options are `-l/--list`, `-a/--all-streams`, `-o FILE`, `-f FD`, stream names, same lines in both tags) — read from source. With no global it finds nothing to bind (the client's exact error text was not read; inferred).
3. Nothing at run time creates the global later: the only caller in the tree frontends is the `if (debug_protocol)` block (rows of §2), and no `weston.ini` key, signal or environment variable reaches it (§2) — read from source (grep) / inferred (no other caller outside the frontends was searched beyond the repository grep for `enable_debug_protocol`, whose hits were the two frontends and `weston-log.c`).
4. Existing wording agrees: `docs/weston-plane-debug-source.md` §3 ("Only if `--debug` is already on") for 12.0.5. The answer is the same for 13.0.1 and 15.0.0.

## 4. The no-flag fallback: flight recorder (13.0.1 only)

| Fact | Where | Tag |
|---|---|---|
| A recorder is created whenever the scope string is non-empty; on 13.0.1 the default string is `log,drm-backend`, so the recorder holds the plane lines from the start with no option | `13.0.1:compositor/main.c:76-77, 4123-4128` | read from source |
| On 15.0.0 the default is `log`: the recorder does **not** hold `drm-backend`; getting it needs `-f log,drm-backend` at start (a changed unit) | `15.0.0:frontend/main.c:79-80, 5396-5400` | read from source |
| The dump is a debug key binding `KEY_D`, registered only if a recorder exists; the handler calls `weston_log_subscriber_display_flight_rec`, which writes the ring to the recorder's `FILE`, which is `stderr` | 13.0.1: `compositor/main.c:3978-3984, 4240-4244`; `libweston/weston-log-flight-rec.c:68`; 15.0.0: `frontend/main.c:5250-5256, 5520-5524` | read from source |
| Debug-key bindings are run by a keyboard grab (`debug_binding_key`), i.e. they need a keyboard on the seat and the debug-binding modifier sequence; no other trigger (signal, socket, protocol) was found | `libweston/bindings.c:464-567` (13.0.1) | read from source (mechanism); whether the board has a keyboard and how to enter the sequence is **not known**; inferred a bonus only |
| Stderr of a systemd unit goes to the journal, so the dump would be read with `journalctl -u weston-graphical-session` | | inferred (not in Weston source; depends on the unit's `StandardError`, not read) |
| The ring is 5 MiB and overwritten; the dump is of "the last repaints", not of a chosen scene, and may be taken only after the scene is stable | `13.0.1:compositor/main.c:75`; man text `weston.man:152-157` | read from source (size, overwrite); use inferred |

Pressing a debug key on a Weston that serves the HDMI session writes to the seat's focused client path only when the grab ends on a non-debug key (`bindings.c:544-549`), which is a risk to what the KVM shows (inferred). Treat as optional.

## 5. (d) Command sequences

Common: the host's redaction step (`scripts/redact-session-logs.sh`, `scripts/redact-weston-log.test.sh` notes: host names in journal prefixes, user names and EDID serials are **known gaps** of `redact-board-log.sh`; check by hand) applies before any Weston log is committed. The parser is `python3 -I scripts/weston-debug-planes-parse.py [--json] [--last] FILE` and works on `weston -l`, the flight-recorder dump or `weston-debug -o` text. `$W` is the board work directory, as in the 2026-12-15 record.

### 5a. If `--debug` is already on the stock command line

```
export XDG_RUNTIME_DIR=/run/user/<uid>     # the Weston session's runtime dir; WAYLAND_DISPLAY as the unit sets it
weston-debug -l                            # lists streams; expect drm-backend among them
weston-debug -o $W/drm-backend-<scene>.log drm-backend &   # subscribe BEFORE the scene is applied
DBG=$!
# ... apply the scene, wait for 2 repaints, take the two debugfs state dumps ...
kill $DBG ; wait $DBG
```

Subscription must precede the repaint because nothing is formatted without a subscriber (§1). Stop `weston-debug` before any `display-guard` stop, because a client that holds the fd can block the compositor if the file blocks (the warning in `weston-log.c:475-490`). Write to a file on the board's disk, not a pipe. Then copy the file off, redact, run the parser. (`weston-debug` use, flags, and the need for the Weston's `XDG_RUNTIME_DIR`: flags read from source, the env setup inferred from `wl_display_connect(NULL)`.)

### 5b. 13.0.1 flight-recorder dump (optional, no flag)

Only if step 1 shows 13.0.1 with no `-f` on the command line (an `-f` without `drm-backend` would remove it from the recorder, `compositor/main.c:4123-4128`). With a keyboard on the seat: apply the scene, wait for two repaints, press the debug-key sequence then `D`, then `journalctl -u weston-graphical-session --since ... > $W/flightrec-<scene>.log`. Redact, then run the parser. Mark the cell "flight recorder dump, not a subscribed stream; covers the last repaints only".

### 5c. Hand-started second instance (not the stock trial)

With the stock session stopped and restored through display-guard as on 2026-12-15, a `weston --debug -l log,drm-backend --log=$W/weston.log --config=$W/weston.ini` run on its own `XDG_RUNTIME_DIR` is **not a unit change** but is a different Weston instance (its own seat, config and renderer options). Its plane choices are not the stock session's, so a comparison from it must say so. It also needs `seatd` or equivalent access that the stopped stock session normally owns. Whether it starts on this image is not known (inferred; this matches `docs/weston-plane-debug-source.md` §3 last row). Not recommended for the WP5 record unless the owner wants it.

## 6. What the record says when the scope is not reachable

In `docs/wp5-trial-stm32mp257f-dk-<date>.md`, for every scene: the column "Weston's own assignment (drm-backend scope)" reads **`not measured`**, with the reason above and one line stating which of the version, command line and `weston-debug` presence was observed in step 1. No substitute is claimed. What the record can still show: the debugfs `state` assignment under the running Weston (two dumps per scene), the kernel `TEST_ONLY` verdicts for the advice with Weston stopped, and the picture. The unproven link "Weston chose X because Y" is not drawn (inferred; Weston's planner rules W1-W16 of `stm32mp257-weston-plane-use-source.md` §3b stay a prediction, not an observation).

## 7. Lines for other documents (not edited here)

- `docs/wp5-not-measured.md`: add "STM32MP257F-DK: Weston `drm-backend` scope, not measured if `--debug` is absent from the stock command line; needs a start flag; `docs/stm32mp257-weston-debug-scope-source.md`".
- `docs/stm32mp257-weston-plane-use-source.md` C7(b): "answered by `stm32mp257-weston-debug-scope-source.md`: `weston-debug` needs `--debug` at start."
- `docs/wp5-compositor-trial-plan.md` §5.D.2: the 13.0.1/15.0.0 flight-recorder default differs (`log,drm-backend` against `log`).

## Not read or not known

- The Weston version, `OPTARGS` and full command line on the board (steps 1 of the verdict).
- ST's patch bodies and whether any ST recipe or unit adds `--debug`, `-l` or `-f` (`weston.service` and `weston-start` were read for the renderer option only; `stm32mp257-weston-plane-use-source.md` S6).
- The 13.0.1 and 15.0.0 log message strings (only 12.0.5 and 14.0.2 were read for them).
- The exact text and exit of the `weston-debug` client when the global is absent; the debug-key modifier sequence; whether the board has a keyboard.
- Environment reads in `libweston/` other than the grep for `WESTON_DEBUG`.
