# WP5 demo: troubleshooting

Companion to [`wp5-demo.md`](wp5-demo.md) (SoW §8 WP5, issue WP5-08). It collects the failure points along that demo path: cross-build, deploy to `/tmp`, the daemon not finding the connector, the lease being refused, and restoring Weston. Written 2026-11-29.

Every entry gives the symptom, the likely cause, the check, the source document and the tag of that source. Tags:

- **observed** (with date): a recorded board or host observation in the source document.
- **read from source**: the source document read code or a script (dated there).
- **inferred**: not taken from a recorded observation. Treat it as a hypothesis to check, not a finding.

Where an entry mixes a recorded part and a guess, the two are labelled separately. This page adds no observation of its own: no board was used, nothing was run, and the source documents are not edited. `<board>` is the ssh destination from the farm lease; no addresses, host names or serial paths belong here.

## 1. Cross-build

### 1.1 `scripts/cross-aarch64.sh` fails at `rustup target add`

- **Symptom:** `rustup target add aarch64-unknown-linux-musl` stops with `detected conflict: 'lib/rustlib/aarch64-unknown-linux-musl/lib/libaddr2line-...rlib'`.
- **Likely cause:** the target's files exist but are not registered with rustup, probably after an interrupted or concurrent install. Host state, not a recipe defect (cause: inferred in the source, "probably").
- **Check:** `rustup target list --installed` against `ls "$(rustc --print sysroot)/lib/rustlib"`. The plain `cargo build --release -p composition-drm-harness --target aarch64-unknown-linux-musl --config 'target.aarch64-unknown-linux-musl.linker="rust-lld"'` of the harness README worked with those files on that host. Repairing the toolchain (`rustup target remove` then `add`) is **inferred** as the fix; it was not tried.
- **Source:** `m1-imx95/lease-run.md` limitation 3 and `m1-imx95-report.md` (Linux i.MX95 builds): **observed 2026-11-27** (failure and the working plain build).

### 1.2 No musl target and no network

- **Symptom:** the script cannot add the target.
- **Likely cause:** the active toolchain lacks `aarch64-unknown-linux-musl` and `rustup target add` needs network once (read from source). The script falls back to a private rustup at the `rust-version` floor (1.83), which also needs network.
- **Check:** `rustup target list --installed`; `HWL_AARCH64_TARGET=gnu` forces the glibc target if a system cross linker is on `PATH` (that binary is dynamic: check `ldd` against the board's glibc).
- **Source:** `imx95-board.md` (Cross-build) and `wp5-demo.md` section 1: **read from source** (scripts read 2026-11-28 in the demo page). The advice to pre-install the target on a connected host is **inferred**.

### 1.3 Rust older than the floor

- **Symptom:** the build fails to compile dependencies on an old `rustc`.
- **Likely cause:** `Cargo.toml` sets `rust-version = "1.83"`; 1.82 fails and 1.83 passes (**observed 2026-11-28**, `docs/msrv.md`, quoted in `wp5-demo.md` section 1).
- **Check:** `rustc --version`. Cross-reference only: `docs/msrv.md` was not re-read for this page.
- **Source:** `wp5-demo.md` section 1.

### 1.4 `build-dlm-aarch64.sh` exits 2 at once

- **Symptom:** the script prints what is missing and exits with status 2; nothing is fetched or created.
- **Likely cause:** no cross toolchain was found among the six routes (`DLM_CC`, `aarch64-linux-gnu-gcc`, `aarch64-linux-musl-gcc`, `zig`, clang with `ld.lld` and `DLM_SYSROOT`, or the self-bootstrapped route 6 that needs `clang`, `python3`, `ar`, `zstd`).
- **Check:** read the printed list; install one of the routes. Route 6 needs network to Debian trixie package mirrors.
- **Source:** `dlm-aarch64.md` (Build): **read from source**, dated 2026-11-28.

### 1.5 `build-dlm-aarch64.sh` refuses the dependency directory

- **Symptom:** the script refuses the directory argument.
- **Likely cause:** it refuses `/tmp` and `/var/tmp` for sources (`dlm-aarch64.md`, Pinned source). With no argument it uses `$CONNECTED_DEPS_DIR`.
- **Check:** pass a directory on disk, for example one in the workspace.
- **Source:** `dlm-aarch64.md`: **read from source**, 2026-11-28. The exact refusal wording was not recorded.

### 1.6 Source fetch fails with `credential missing host field`

- **Symptom:** `fatal: refusing to work with credential missing host field` for the fetch by hash and for the fetch-all fallback; the script stops before building. An earlier try showed `Resolving timed out`.
- **Likely cause:** the host user's global git configuration sets an https client certificate (`http.sslcert`/`http.sslkey`) and git asks for a credential. The server itself was reachable (`curl` gave HTTP 200).
- **Check:** `git ls-remote https://gerrit.automotivelinux.org/gerrit/src/drm-lease-manager` fails the same way. Workaround that worked: `GIT_CONFIG_GLOBAL=/dev/null scripts/build-dlm-aarch64.sh "$CONNECTED_DEPS_DIR"`. A host without such a configuration needs none.
- **Source:** `m1-imx95/lease-run.md` limitation 1: **observed 2026-11-27** (the cause was diagnosed there from the configuration; the first timeout was not explained).

### 1.7 Result is not static or not aarch64

- **Symptom:** `file` on a binary does not read `ELF 64-bit LSB executable, ARM aarch64 ... statically linked`. `cross-aarch64.sh` exits non-zero in that case; `build-dlm-aarch64.sh` fails if the daemon is not aarch64 and only warns if it is not static.
- **Likely cause:** a wrong or fallback target or toolchain route (inferred).
- **Check:** `file` on the outputs; `readelf -d out/bin/drm-lease-manager` should say "There is no dynamic section in this file". Good results of a host build are quoted in `dlm-aarch64.md` (Build record).
- **Source:** `dlm-aarch64.md`: **observed 2026-11-28** (host build record, host only); the cause guess is **inferred**.

### 1.8 Warnings that are not failures

- The format-string warning in upstream `main.c` `usage()`, and the garbled first line of `drm-lease-manager --help`, are known upstream bugs (stray comma). Not a build error.
- **Source:** `dlm-aarch64.md` (Build record, Caveats): **read from source**, 2026-11-28; `--help` ran on the board with exit 0 (**observed 2026-11-27**, `m1-imx95/lease-run.md`).

## 2. Deploy to `/tmp` on the board

### 2.1 Binary will not execute from `/tmp`

- **Symptom:** `Permission denied` or `exec format error` when starting `/tmp/drm-lease-manager`, `/tmp/drm-harness` or `/tmp/probe`.
- **Likely cause (inferred):** missing `chmod +x`, `/tmp` mounted `noexec`, or a binary built for the wrong architecture. On the M1 board, `/tmp` allowed execution (the runs worked from it, **observed 2026-11-27**), so the first and third are the likelier ones there.
- **Check:** `ssh <board> 'ls -l /tmp/drm-lease-manager; mount | grep " /tmp "'` and `file` on the copy. `dlm-aarch64.md` lists the `noexec` check as a pre-run check (**read from source**, 2026-11-28).
- **Source:** `m1-imx95/lease-run.md` (runs from `/tmp`), `dlm-aarch64.md` (What the board session must check).

### 2.2 `Illegal instruction` from the daemon

- **Symptom:** `/tmp/drm-lease-manager --help` dies with "Illegal instruction".
- **Likely cause:** CPU features; the build is generic armv8-a (read from source). It did not occur on the M1 board: `--help` exited 0 (**observed 2026-11-27**).
- **Check:** report the CPU features from `/proc/cpuinfo` if it happens.
- **Source:** `dlm-aarch64.md` check 2: **read from source**, 2026-11-28; the board outcome from `m1-imx95/lease-run.md`.

### 2.3 `scripts/imx95-session.sh deploy` copied only the harness

- **Symptom:** `/tmp/drm-lease-manager` does not exist after `deploy`.
- **Likely cause:** `deploy` builds and copies only `probe` and `drm-harness`. The daemon is copied by hand with `scp` (read from source).
- **Check:** `ssh <board> 'ls /tmp'`; the deploy list is `/tmp/imx95-session.files`.
- **Source:** `wp5-demo.md` sections 3 and 4: **read from source** (read 2026-11-28 in that page).

### 2.4 Stale files from an earlier session

- **Symptom (inferred):** leftover `/tmp/lease-dlm`, a socket or lock file, or a running daemon from an earlier session.
- **Likely cause:** the daemon was not stopped or the clean-up step was skipped. After a SIGTERM the daemon's socket `hwlayer` and `hwlayer.lock` were removed with it on the M1 run (**observed 2026-11-27**).
- **Check:** `ssh <board> 'pidof drm-lease-manager drm-harness; ls -la /tmp'`; on the M1 board `/tmp` held only system entries before and after the sessions.
- **Source:** `m1-imx95/lease-run.md` (Weston before and after).

### 2.5 Board rules that limit the fix

Write only under `/tmp`; install no packages; no U-Boot environment change; never write the eMMC boot partitions. A fix that needs any of these is out of scope for the demo.
- **Source:** `imx95-board.md` (Board rules). Tag: **inferred** (the page says the board description is as given to its author; no board observation is dated there).

## 3. drm-lease-manager does not find the connector or the lease

The recorded good run listed `LVDS-1` with planes 31 and 51 and the daemon created `/tmp/lease-dlm/hwlayer` and `hwlayer.lock` (**observed 2026-11-27**, `m1-imx95/lease-run.md`). The entries below are what the source documents say can go wrong. None was observed to occur on the board; the symptoms are read from source or inferred.

### 3.1 Config is silently ignored

- **Symptom:** the daemon starts, but no socket named `hwlayer` appears; leases are named `card<minor>-<connector>` instead.
- **Likely cause:** on a TOML parse error, a missing `lease` array or a missing `name`, `parse_config()` returns 0 and the daemon falls back to one lease per connector. Also `-c /tmp/dlm.toml` silently drops the path: `-c` takes no argument, and the default `/etc/drm-lease-manager.toml` is used.
- **Check:** use `--config /tmp/dlm.toml`; `-u` needs an argument (`-u 1`) and the DRM device goes last; read the `-v` log; `ls /tmp/lease-dlm` shows the actual lease names.
- **Source:** `dlm-aarch64.md` (Caveats): **read from source**, 2026-11-28 (`main.c:46,52-53`, `configuration-guide.md:76-90`).

### 3.2 Connector name does not match

- **Symptom:** no lease for the intended output.
- **Likely cause:** the `connectors` entry and the `[LVDS-1]` table must name the connector as the daemon builds it. On the M1 board it is `LVDS-1` (connector id 41). A different carrier or panel can have another name (inferred).
- **Check:** `/tmp/probe --raw` lists the connectors; whether the probe may run while Weston owns the display is not recorded (`wp5-demo.md` section 4), so stop Weston first if it fails. The topology probe of 2026-11-28 is `imx95-probe-2026-11-28.txt` (linked from `m1-imx95-report.md`).
- **Source:** `wp5-demo.md` section 4, `m1-imx95-report.md`: **observed 2026-11-27 and 2026-11-28** for the M1 board; the mismatch cause is **inferred**.

### 3.3 Wrong plane id

- **Symptom:** lease creation fails, the client is refused.
- **Likely cause:** a listed plane id that does not exist makes lease creation fail. Ids 31 (primary) and 51 (overlay) of CRTC 39 are those of the M1 board only.
- **Check:** `-v` log of the first lease request, including any `EINVAL`/`EPERM` from `drmModeCreateLease`; compare with `/tmp/probe --raw`.
- **Source:** `dlm-aarch64.md` (Caveats, check 4 and 5): **read from source**, 2026-11-28; ids **observed 2026-11-27**.

### 3.4 Nothing at the socket path

- **Symptom:** `dlm-client-test hwlayer` or the harness cannot connect.
- **Likely cause:** `DLM_RUNTIME_PATH` differs between daemon and client (the compiled-in default is a build-host path); the directory was not created (the server does not `mkdir`); or the path exceeds 108 bytes (`ENAMETOOLONG`).
- **Check:** `mkdir -p /tmp/lease-dlm`; set the same `DLM_RUNTIME_PATH` for the daemon and the client; the harness takes `--dlm-dir /tmp/lease-dlm`.
- **Source:** `dlm-aarch64.md` (wire protocol): **read from source**, 2026-11-28.

### 3.5 The `-v` log is empty

- **Symptom:** `/tmp/dlm-daemon.log` stays empty despite `-v`.
- **Likely cause:** stdout buffering of a file never flushed when the daemon is killed by SIGTERM (inferred in the source, not checked).
- **Check:** do not rely on the file; the observed log held one line, the refusal of a second client.
- **Source:** `m1-imx95/lease-run.md`: **observed 2026-11-27** (empty log); the cause is **inferred** there.

## 4. The lease is refused, or Weston still holds the connector

### 4.1 Weston holds DRM master

- **Symptom (inferred):** the daemon cannot become DRM master or create the lease, so a client gets no fd. The exact error was **not recorded**: the M1 runs stopped Weston first every time, and no run with Weston active exists.
- **Likely cause:** Weston owns the display by default and holds DRM master. A lease needs the lessor to be master.
- **Check:** `scripts/imx95-session.sh display-owner status`; `ssh <board> 'systemctl is-active weston.service weston.socket wayland-app-launch.service'`. Run `display-owner stop` before the daemon, as in `wp5-demo.md` section 5. If the daemon still fails, record the exact error (check 3 in `dlm-aarch64.md`).
- **Source:** `imx95-board.md` (Board rules), `dlm-aarch64.md` (Caveats), `m1-imx95-report.md` condition 6 (no Weston lease; Weston stopped in every run): **read from source** for the rule; the failure text is **inferred**.

### 4.2 Weston came back by itself

- **Symptom (inferred):** the daemon or harness fails mid-session because Weston restarted.
- **Likely cause:** on the M1 run `weston.socket` stayed listening and did not re-activate Weston during the session (**observed 2026-11-27**). If another image keeps a socket-activated or restarted unit, it could. That is a guess for other images.
- **Check:** `systemctl is-active weston.service` during the session.
- **Source:** `m1-imx95/lease-run.md` (Weston before and after).

### 4.3 Second client refused: expected

- **Symptom:** `VERDICT two-planes FAIL open ...: lease refused: the lease manager closed the connection`; the daemon log has `ERROR: Can't fulfill lease request: lease=hwlayer`.
- **Likely cause:** only one client per lease unless the daemon runs with `-t` (`--lease-transfer`); then the old client is disconnected instead. A refusal is an EOF on the socket (no status field). The first holder was not disturbed.
- **Check:** is another harness or `dlm-client-test` still running (`pidof drm-harness`)? That is the intended behaviour, not a fault.
- **Source:** `m1-imx95/lease-run.md`: **observed 2026-11-27**; protocol detail `dlm-aarch64.md`: **read from source**, 2026-11-28. `-t` was not tried on the board.

### 4.4 A client stays refused after its predecessor ended

- **Symptom (inferred):** the next client is refused although none is visible.
- **Likely cause:** a client that is still running, or a lease kept by `-k` (`--keep-on-crash`) after a disconnect without release. Not seen on the board; `-k` and `-t` were not tried.
- **Check:** `pidof drm-harness dlm-client-test`; restart the daemon.
- **Source:** `dlm-aarch64.md` (Release, Caveats): **read from source**, 2026-11-28; `m1-imx95/lease-run.md` limitation 2 (not covered).

### 4.5 `revoke` scenario fails with `--source dlm`

- **Symptom:** `VERDICT revoke FAIL revoke needs --source kernel-lease: this process must be the lessor`.
- **Likely cause:** by design: with the daemon the lessor is another process.
- **Check:** none needed; run `revoke` with `--source kernel-lease` or do not run it in the daemon demo.
- **Source:** `m1-imx95/lease-run.md` limitation 4: **observed 2026-11-27**.

### 4.6 Lessor dies while a client holds the lease

- **Symptom:** `Backend(DeviceLost)` at the next `Engine::validate` (frame 355 in the recorded run); `rotate` counts two releases as violations.
- **Likely cause:** the kernel revoked the lease with the lessor's master descriptor. No hang, no kernel message.
- **Check:** is the daemon still running (`pidof drm-lease-manager`)?
- **Source:** `m1-imx95/lease-run.md` (lessor killed during a rotation): **observed 2026-11-27**.

## 5. Restoring Weston afterwards

Order and the required result are in `wp5-demo.md` section 6. Recorded behaviour on the M1 board (**observed 2026-11-27**, `m1-imx95/lease-run.md`, "Weston before and after"): `systemctl stop weston.service` also stopped `wayland-app-launch.service` (it `Requires=` Weston); restore was `systemctl start weston.service`, then `systemctl start wayland-app-launch.service`; both and `weston.socket` were `active` about ten seconds later, same boot, demo back on the panel.

### 5.1 `weston.service` is not active after the session

- **Symptom:** `display-owner start` does not print `... is active again`, or the panel stays blank.
- **Likely cause (inferred):** the daemon or harness still holds the DRM device, or the unit failed to start.
- **Check:** `pidof drm-lease-manager drm-harness` (on the M1 run `pidof` was empty after `kill -TERM`); stop leftovers (`pkill -TERM drm-lease-manager`), then `systemctl start weston.service`, `systemctl is-active weston.service`. `journalctl -u weston.service` for the reason is **inferred** as the next step; no such failure was observed.
- **Source:** `imx95-board.md` (Board rules): restore, confirm, or say so in the report (**inferred** tag on that page); procedure **observed 2026-11-27**.

### 5.2 Weston is active but the demo application is not

- **Symptom:** the panel shows Weston but not the demo.
- **Likely cause:** `wayland-app-launch.service` was stopped with Weston and not started again.
- **Check:** `systemctl is-active wayland-app-launch.service`; if it was active before and is not, `systemctl start wayland-app-launch.service` (also the instruction in `wp5-demo.md` section 6).
- **Source:** `m1-imx95/lease-run.md`: **observed 2026-11-27**.

### 5.3 What not to do

No reboot, no U-Boot environment change, nothing written outside `/tmp` (`wp5-demo.md` section 6, `imx95-board.md`). If Weston cannot be restored, say so in the report. Tag: **read from source** for the rules; they are stated, not observed.

### 5.4 `/tmp` not back to its original state

- **Symptom:** extra entries in `/tmp` after the session.
- **Likely cause (inferred):** a clean-up step was skipped.
- **Check:** `scripts/imx95-session.sh cleanup` removes the probe, the harness and the session records; remove `/tmp/lease-dlm`, `/tmp/dlm.toml`, `/tmp/dlm-daemon.log`, `/tmp/drm-lease-manager` and `/tmp/dlm-client-test` by hand (`wp5-demo.md` section 6). On the M1 board `/tmp` held only system entries afterwards (**observed 2026-11-27**).
- **Source:** `wp5-demo.md` section 6, `m1-imx95/lease-run.md`.

## 6. Not covered, and what this page is not

- The walk-through of `wp5-demo.md` on the board (its section 9) was not run when this page was written (2026-11-29): no failure on this page comes from that walk-through. Later items may add dated observations; until then, entries marked inferred or read from source are hypotheses.
- Not measured: how often any of these failures occurs.
- Not covered: Weston running a lease (the AGL `--drm-lease` client route, `weston-imx-lease.md`), because the demo does not use it; the CM4 and other boards.
- The Weston version on the board image is recorded as 12.0.4 in `m1-imx95-report.md` (**observed 2026-11-28**); `weston-imx-lease.md` still treats it as inferred. Not relied on here.
