# WP5 reproducible demo: clean checkout to the M1 demo on the Verdin iMX95

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

SoW §8 WP5 asks for a reproducible demo (issue WP5-08). This page is the path from a clean checkout of this repository to the M1 demo on the Verdin iMX95: pinned versions, cross-build, deploy, run, expected output, and how to put the board back. The demo is the lease route of `docs/m1-imx95/lease-run.md`: AGL drm-lease-manager leases the LVDS output with two planes, and `drm-harness` is its lease client and composes two layers on two planes. The master-descriptor route is a short variant at the end.

Status, written 2026-11-28 at commit `df507ed60b25d5bbaa1b97903ee9674de29fb223`:

- **Host part: verified** from a fresh checkout (host only, 2026-11-28, see "Host verification").
- **Board part: walked once on 2026-11-28** at commit `e766b4dbb35d08df34c428e4f2ff491c808b2443` (observed 2026-11-28, see "Walk-through on the board" at the end). Both harness scenarios passed through the lease and the camera showed the expected picture. The walk-through found one wrong step (section 6 `pkill`) and three unclear ones, corrected below. The expected lines in section 5 still come from `docs/m1-imx95/lease-run.md` (observed 2026-11-27); section 9 gives the 2026-11-28 figures.
- **Board part: walked a second time on 2026-12-03** at commit `74e350181cdeb57eccd52216e4c2175fa11728c3` (observed 2026-12-03, section 9): both lease-route VERDICT lines PASS, board restored, no camera. That run found two more host traps (no `file`, zig route of the daemon build), noted in sections 1 and 3 — the `file` one no longer applies to `scripts/cross-aarch64.sh`, see "Host walk-through, observed 2026-12-08" in section 8 — and confirmed the section 6 `pkill` problem from the 2026-11-28 run (it ran from a copy that did not have that fix yet).

The page holds no addresses, host names, users, serial paths or credentials. `<board>` is the ssh destination (`user@host`) from the farm lease; `$IMX95_SSH` holds the same value in the shell and is never written to a file.

## 1. Pinned versions

| Item | Pin | Source of the pin |
| --- | --- | --- |
| This repository | the commit you check out. This page was written against `df507ed60b25d5bbaa1b97903ee9674de29fb223`, but the page itself only exists from `e766b4dbb35d08df34c428e4f2ff491c808b2443` on. Use a commit that contains this page, and check that `git log df507ed60b25d5bbaa1b97903ee9674de29fb223..HEAD -- scripts/cross-aarch64.sh scripts/build-dlm-aarch64.sh scripts/imx95-session.sh tools/drm-harness` lists no change you have not read. The board walk-through of 2026-11-28 used `e766b4dbb35d08df34c428e4f2ff491c808b2443`. Record `git rev-parse HEAD` with every run. | `git rev-parse HEAD` |
| Rust, for the cross-build | `Cargo.toml` `rust-version = "1.83"` (the floor; `docs/msrv.md`, observed 2026-11-28: 1.82 fails, 1.83 passes). No `rust-toolchain` file exists. `scripts/cross-aarch64.sh` uses the **active** toolchain if it has the musl target, else `rustup target add`, else a private rustup at the `rust-version` (`HWLAYER_XBUILD_TOOLCHAIN` overrides). Host verification below used stable `rustc 1.99.0 (b940084d7 2026-09-28)`. | `Cargo.toml`, `scripts/cross-aarch64.sh` (read from source) |
| Rust target | `aarch64-unknown-linux-musl`, static, linked by the toolchain's `rust-lld` | `scripts/cross-aarch64.sh` |
| Dependencies of the Rust build | `Cargo.lock` is committed; pass `--locked` | repository |
| drm-lease-manager | `68c48758c46d93c8e83abb2fb1ec168fa13d1a53` (version 0.1.0), `https://gerrit.automotivelinux.org/gerrit/src/drm-lease-manager` | `docs/dlm-aarch64.md`, `scripts/build-dlm-aarch64.sh` |
| libdrm | `25dec5b91fe4d2638787d033a0b22b6c1dc145e0` (tag `libdrm-2.4.123`), `https://gitlab.freedesktop.org/mesa/libdrm.git` | same |
| tomlc99 | `62ce93ceb713dc49909d0fef1411f9d37bef83f2`, `https://github.com/cktan/tomlc99` | same |
| Host tools | `file`, for the daemon build only: `scripts/cross-aarch64.sh` does **not** need it and exits 0 without it, reading the ELF header itself (observed 2026-12-08; it needed `file` at commit `74e350181cdeb57eccd52216e4c2175fa11728c3`, observed 2026-12-03, before the `od` fallback); for the daemon `git`, `meson`, `ninja`, `pkg-config`, `file` (read from source: `scripts/build-dlm-aarch64.sh` requires it; with the zig route it is needed in addition to zig, meson and ninja, `docs/dlm-aarch64.md`, observed 2026-12-08; a root-less `file` also needs `libmagic1t64` and `libmagic-mgc`, observed 2026-12-08). **The zig route needs meson >= 1.6.0** (read from source: `scripts/build-dlm-aarch64.sh`; `docs/dlm-aarch64.md`): older meson (Ubuntu 24.04 packages 1.3.2) does not recognise zig's linker, and the script then prints `zig found, but meson <version> cannot drive zig cc (needs meson >= 1.6.0); trying the next route` and skips the zig route for the next one. To get a newer meson without changing the system: `python3 -m venv "$TMPDIR/meson-venv" && "$TMPDIR/meson-venv/bin/pip" install 'meson>=1.6'`, then put `"$TMPDIR/meson-venv/bin"` first on `PATH` (the venv is not run by this page, not measured here). A cross toolchain: one of `aarch64-linux-gnu-gcc`, `aarch64-linux-musl-gcc`, `zig`, clang with `ld.lld` and a sysroot, or (route 6) `clang`, `python3`, `ar`, `zstd` and network access to Debian trixie packages, which the script fetches and unpacks without root. If `meson` is unpacked from a package or wheel rather than installed, put its Python package directory on `PYTHONPATH` before running the script, because meson re-invokes itself (observed 2026-12-08, section 8; `LD_LIBRARY_PATH` and `MAGIC` likewise for an unpacked `file`) | `docs/dlm-aarch64.md`, `scripts/cross-aarch64.sh`, section 8 |
| Board | Toradex Verdin iMX95 WB on a Mallow carrier (Verdin Development Board), 10.1" LVDS panel on X12 (connector `LVDS-1`), Toradex Reference Multimedia Image 7.8.0 (`TDX Wayland with XWayland 7.8.0+build.17 (scarthgap)`, Yocto, not Torizon), kernel `6.6.157-7.8.0`, driver `imx95-dpu`, Weston 12.0.4 | observed 2026-11-27 and 2026-11-28, `docs/m1-imx95-report.md` |

Every source of drm-lease-manager is pinned by full commit hash; tag and branch names are never used to check anything out (`docs/dlm-aarch64.md`, "Pinned source"). Do not override `DLM_COMMIT`, `LIBDRM_COMMIT` or `TOML_COMMIT` for a reproducible run.

## 2. Clean checkout and host checks

```sh
git clone git@github.com:signal-slot/hwlayer-manager.git
cd hwlayer-manager
git checkout e766b4dbb35d08df34c428e4f2ff491c808b2443   # or a later commit you record (section 1)
git status --short                                      # must print nothing
git rev-parse HEAD                                      # write this into the run record
```

Host checks (they show that host tests and builds pass; they say nothing about the board):

```sh
sh scripts/check-all.sh
# or the parts: cargo fmt --check; cargo clippy --workspace --all-targets -- -D warnings; cargo test --workspace --locked
```

If the host's global git configuration sets an https client certificate, the drm-lease-manager fetch can fail with `credential missing host field`; run the daemon build with `GIT_CONFIG_GLOBAL=/dev/null` (`docs/m1-imx95/lease-run.md`, limitation 1, observed 2026-11-27).

## 3. Cross-build

Harness and probe, static aarch64 (read from `scripts/cross-aarch64.sh` and `scripts/cross-aarch64-README.md`):

```sh
scripts/cross-aarch64.sh
# stdout, one path per line:
#   target/aarch64-unknown-linux-musl/release/examples/probe
#   target/aarch64-unknown-linux-musl/release/drm-harness
```

The script ends by checking both outputs and exits non-zero unless both are ARM aarch64 executables. With `file` on `PATH` it runs `file` and accepts any description containing `ARM aarch64` — it does **not** check for static linking. Without `file` it reads the first 20 bytes with `od` and checks the ELF magic, class, endianness, type and machine itself, printing `ELF 64-bit LSB executable, ARM aarch64 (from the ELF header; file(1) not installed)` (`scripts/cross-aarch64.sh`, read from source; both forms observed 2026-12-08, section 8). The CI form of the harness line is `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`; add `--locked` to the other build to keep `Cargo.lock` fixed.

drm-lease-manager, `dlm-client-test` and `libdlmclient.a`, from the pinned sources:

```sh
scripts/build-dlm-aarch64.sh <DEPS_DIR>
# <DEPS_DIR>: an ABSOLUTE path for the fetched sources, never /tmp or /var/tmp
# (the script refuses those); without the argument it uses $CONNECTED_DEPS_DIR.
# Build tree: $TMPDIR/dlm-aarch64-build, else target/dlm-aarch64-build in the repository.
# Result: <build tree>/out/bin/drm-lease-manager, out/bin/dlm-client-test,
#         out/lib/libdlmclient.a, out/include/libdlmclient/dlmclient.h
```

Two traps, both observed 2026-11-28 in the walk-through:

- A **relative** `<DEPS_DIR>` makes the libdrm configure step fail with `ERROR: C shared or static library 'rt' not found`. The route-6 toolchain passes `--sysroot=<DEPS_DIR>/aarch64-toolchain/sysroot` to meson, which runs in the build tree, so a relative sysroot path points to nothing. Pass an absolute path.
- A source directory under `<DEPS_DIR>` that holds only an empty `.git` (an interrupted earlier fetch) makes the script stop with `error: No such remote 'origin'` before fetching. Use another `<DEPS_DIR>`, or remove that half-made directory if it is yours.

One more, zig route (read from source at commit `77e04e8f`, the script fix): with zig on `PATH` and no other cross compiler, the script's plain zig route builds the pinned drm-lease-manager and libdrm sources itself; it adds `-D_GNU_SOURCE -include string.h`, `zig ar` and no stripping. Do not override the compiler, archiver or strip command by hand. The host still needs `file`, `meson` and `ninja` on `PATH`, plus `git`, `pkg-config` and zig. The result is static musl and not stripped. This build-step text was changed at commit `170d063ea93f`; the plain zig route was run once after that fix and passed (observed 2026-12-07, `docs/dlm-aarch64.md`, "zig route flags"): static aarch64, one harmless `_GNU_SOURCE` redefined warning, not executed on a board. The first 2026-12-08 host walk-through in section 8 did not use it (no zig on that host; the script's own order chose route 6); the second one did, and the plain zig route **failed** at the libdrm configure step on a host with `libc6-dev` installed (observed 2026-12-08, section 8). On 2026-12-03 the old instruction (hand-set compiler flags) was needed because the plain route failed; see the dated walk-through record below, which is history and used the old instruction.

The last lines of the script print the three pins and the paths. A good result for the daemon reads `ELF 64-bit LSB executable, ARM aarch64, ... statically linked, ... stripped`. If no cross toolchain is found the script prints what is missing and exits 2 before fetching anything (`docs/dlm-aarch64.md`). The compiled-in socket directory is a build-host path, so `DLM_RUNTIME_PATH` must always be set at run time.

`scripts/imx95-session.sh deploy` builds and copies only `probe` and `drm-harness`. The daemon is copied by hand (next section).

## 4. Deploy to `/tmp` on the board

Nothing is installed into the image; only `/tmp` is written (`docs/imx95-board.md`, board rules). With `$B` = the build tree of the daemon (`<build tree>/out`):

```sh
export IMX95_SSH='<board>'            # from the farm lease; never written to a file
scripts/imx95-session.sh deploy       # probe and drm-harness to /tmp, listed in /tmp/imx95-session.files
scp "$B/bin/drm-lease-manager" "$IMX95_SSH":/tmp/drm-lease-manager
scp "$B/bin/dlm-client-test"   "$IMX95_SSH":/tmp/dlm-client-test      # optional, upstream's test client
```

Write the daemon config on the board. The plane ids 31 and 51 are the primary and an overlay of CRTC 39 on the board of the M1 run (observed 2026-11-27). Check them on your board first with `/tmp/probe --raw`. It runs while Weston owns the display (observed 2026-11-28: exit 0, `KEPT output=0 crtc=39 primary=31 overlay=51,59,67,75,83`). A wrong id makes lease creation fail (`docs/dlm-aarch64.md`):

```sh
ssh "$IMX95_SSH" 'cat > /tmp/dlm.toml' <<'EOF'
[[lease]]
name = "hwlayer"
connectors = ["LVDS-1"]

[LVDS-1]
planes = [31, 51]
EOF
ssh "$IMX95_SSH" 'chmod +x /tmp/drm-lease-manager /tmp/dlm-client-test; file /tmp/drm-lease-manager 2>/dev/null; /tmp/drm-lease-manager --help; mkdir -p /tmp/lease-dlm'
```

The daemon's `--help` prints `-c, --config` and lists `-u` without an argument; the parser does otherwise (`docs/dlm-aarch64.md`, "Option parsing", read from source). Follow the command line in section 5, not the help text.

Before the run, record the state to restore: `scripts/imx95-session.sh display-owner status` (Weston unit and whether it is active). Expect `weston.service`, `weston.socket` and `wayland-app-launch.service` active on the Reference Multimedia Image (observed 2026-11-27). Also run `systemctl is-active weston.service weston.socket wayland-app-launch.service` over ssh and write the three answers down: section 6 restores exactly the units that were `active` here. `display-owner start` does not start `wayland-app-launch.service` (the 2026-12-03 walk-through had to start it by hand, section 9).

## 5. Run: the lease route

Weston holds DRM master, so it is stopped first and started again at the end, whatever happens. `display-owner stop` records whether the unit was active, so `display-owner start` restores only what was running. Stopping `weston.service` also stops `wayland-app-launch.service`; systemd warns that `weston.socket` stays active (observed 2026-11-28). The board's busybox `fuser` has no `-v`, so the holder list of `display-owner stop` prints a usage message instead; that is harmless.

```sh
S=scripts/imx95-session.sh
$S display-owner stop
# daemon, in the background on the board, as in lease-run.md (note: --config, not -c; -u needs an argument; device last)
ssh "$IMX95_SSH" 'DLM_RUNTIME_PATH=/tmp/lease-dlm setsid /tmp/drm-lease-manager --config /tmp/dlm.toml -v -u 1 /dev/dri/card0 >/tmp/dlm-daemon.log 2>&1 </dev/null &'
# optional check that the socket exists and the lease reaches a client
ssh "$IMX95_SSH" 'ls /tmp/lease-dlm; DLM_RUNTIME_PATH=/tmp/lease-dlm /tmp/dlm-client-test hwlayer'
# demo: the harness as lease client, two layers on two planes, held 30 s for a camera or an observer
$S --out ./board-logs run dlmd-two-planes -- /tmp/drm-harness --connector LVDS --profile imx95 --source dlm --lease hwlayer --dlm-dir /tmp/lease-dlm --seconds 30 two-planes
# optional: frame statistics through the lease
$S --out ./board-logs run dlmd-rotate -- /tmp/drm-harness --connector LVDS --profile imx95 --source dlm --lease hwlayer --dlm-dir /tmp/lease-dlm --frames 1800 rotate
```

The display is shown only through this lease: the harness never holds a master descriptor on this route. Option meaning: `docs/dlm-aarch64.md` (daemon), `tools/drm-harness/README.md` (harness), `scripts/imx95-session-README.md` (`run` saves `<name>.header`, `.stdout`, `.stderr` under `--out`).

### Expected output

From `docs/m1-imx95/lease-run.md`, drm-lease-manager route (observed 2026-11-27 on the board, kernel `6.6.157-7.8.0`; the figures vary slightly between runs):

- `dlm-client-test hwlayer` prints `crtc-id: 39`, `connector-id: 41`, `plane-id: 51`, exit 0. It lists planes without universal planes, so it does not show the primary.
- `two-planes`, last line:
  `VERDICT two-planes PASS 2 buffers on planes 31,51 (bottom,top)`.
  The `assign` records put layer 0 on plane 31 (primary, full screen, 1280x800) and layer 1 on plane 51 (overlay, 640x400 at 320,200). On the panel: a blue full-screen layer with a white edge and a red rectangle with a yellow edge on top in the middle (the harness's `expect` text). Through the camera, the red fill may look orange to yellow and the blue uneven: glare and viewing angle, not the buffer (observed 2026-11-28). Judge the geometry from a camera still, not the colours.
- `rotate` (`--frames 1800`), last line:
  `VERDICT rotate PASS 1800 frames, 3 buffers per plane, 3598 releases in order, 0 dropped, 0 missed vblanks` (observed 2026-11-27).
  Observed on that run (2026-11-27): latch interval median 16 668 µs, submit-to-latch median 11 303 µs, `Engine::validate` median 140 µs.
- A second harness started while the first holds the lease is refused: `VERDICT two-planes FAIL open ...: lease refused: the lease manager closed the connection` (expected: one client per lease without `-t`).
- `scripts/imx95-session.sh run` exit status is 0 for a PASS; the harness exits 0 only if all scenarios passed.

A different board or kernel can legitimately give other plane ids, figures or a refusal; record those as found and do not edit this section to match.

## 6. Put the board back

Always, also after a failure:

```sh
# not pkill: the name is longer than 15 characters, so `pkill drm-lease-manager` matches nothing;
# and not `pkill -f drm-lease-manager`: it also matches and ends this ssh shell (observed 2026-12-03)
ssh "$IMX95_SSH" 'p=$(pidof drm-lease-manager) && kill -TERM $p; sleep 1; pidof drm-lease-manager drm-harness || echo none left'
ssh "$IMX95_SSH" 'rm -rf /tmp/lease-dlm /tmp/dlm.toml /tmp/dlm-daemon.log /tmp/drm-lease-manager /tmp/dlm-client-test'
$S display-owner start                 # starts Weston only if it was active; waits for "active"
$S cleanup                             # removes /tmp/probe, /tmp/drm-harness and the session records
ssh "$IMX95_SSH" 'systemctl is-active weston.service weston.socket wayland-app-launch.service; ls -la /tmp'
# if wayland-app-launch.service was active before the run and is not now, start it and check it again:
ssh "$IMX95_SSH" 'systemctl start wayland-app-launch.service; systemctl is-active wayland-app-launch.service'
```

Do this check last, and repeat it if other work may touch the board: on 2026-12-03 the unit was inactive after a walk-through and again later, after other work had restarted Weston without it (section 9). Leave a unit inactive only if it was inactive in the record taken before the run.

The daemon must be gone **before** `display-owner start`: while it runs it holds DRM master, and Weston's start fails (`Job for weston.service failed because the control process exited with error code`, observed 2026-11-28 with the old `pkill` line). If that happened, stop the daemon, then `systemctl reset-failed weston.service` and run `display-owner start` again.

Required result: `display-owner start` prints `... is active again`, `systemctl is-active` prints `active` for the units that were active before (if `wayland-app-launch.service` was active and is not, `systemctl start wayland-app-launch.service`), and `/tmp` holds only its system entries as before. This is what the M1 run did (`docs/m1-imx95/lease-run.md`, "Weston before and after"). If Weston cannot be restored, say so in the report. No reboot, no U-Boot environment change, nothing written outside `/tmp`.

## 7. Variant: master-descriptor route

`docs/m1-imx95-report.md` condition 3 is evidence from the master-descriptor route, not from a lease. With Weston stopped (section 5) and no daemon:

```sh
$S --out ./board-logs run two-planes -- /tmp/drm-harness --connector LVDS --profile imx95 --seconds 10 two-planes
```

Expected last line (observed 2026-11-27, `docs/m1-imx95/master-run.md`, `docs/m1-imx95-report.md`): `VERDICT two-planes PASS 2 buffers on planes 31,51 (bottom,top)`. Restore as in section 6 (no daemon to stop). The lease route above is the demo of this page.

## 8. Host verification

Fresh checkout of commit `df507ed60b25d5bbaa1b97903ee9674de29fb223`, **host only, 2026-11-28**. x86-64 Linux host, `rustc 1.99.0 (b940084d7 2026-09-28)` (active toolchain already had the musl target: `toolchain: active`), clang 22.1.8, meson 1.11.2, ninja. The checkout was a clean `git worktree` of that commit on the host (a plain `git clone` was refused by the task sandbox); the build tree was `target/` inside it, so nothing came from another build. Commands as written in section 3:

- `scripts/cross-aarch64.sh`: **passed**, exit 0. The two outputs were `target/aarch64-unknown-linux-musl/release/examples/probe` and `.../release/drm-harness`, each `ELF 64-bit LSB executable, ARM aarch64, version 1 (SYSV), statically linked, not stripped`. Build time 6.2 s and 11.3 s with the crates compiled from scratch (the cargo registry was already cached on that host, so this does not show a cold download).
- `scripts/build-dlm-aarch64.sh <DEPS_DIR>`: **passed**. It ran on this host (route 6 toolchain, Debian arm64 sysroot, already unpacked in the dependency cache; sources fetched or checked out at the three pins, which the script printed at the end: drm-lease-manager `68c48758c46d`, libdrm `25dec5b91fe4`, tomlc99 `62ce93ceb713`). `out/bin/drm-lease-manager` and `out/bin/dlm-client-test`: `ELF 64-bit LSB executable, ARM aarch64, version 1 (GNU/Linux), statically linked, for GNU/Linux 3.7.0, stripped`; `out/lib/libdlmclient.a` and `out/include/libdlmclient/dlmclient.h` present. The only warning is the known `usage()` format warning in upstream `main.c`.
- Not run in that checkout: `scripts/check-all.sh` and `cargo test` (covered by CI and by other items; this item is documentation).

None of this is hardware evidence.

### Host walk-through, observed 2026-12-08

**Host only.** Sections 2 and 3 were followed as written, from a fresh clone of this repository, up to the cross-built artefacts, on a host with none of the host tools the daemon build needs (`PATH` listed under Setup). **The deploy, run and restore steps on the board — sections 4 to 7, the master-descriptor variant included — are not covered by this walk-through**: nothing was copied to, or run on, any board, and no line below is hardware evidence.

Setup (observed 2026-12-08):

- Checkout: a fresh `git clone` of the repository into a scratch directory outside the repository, `git status --short` empty, `git rev-parse HEAD` = `b227e9d6a2d0190358803b839e4e62a3f2f3c766` (the tip of `main` then). The clone used the https URL of the same repository: the ssh URL of section 2 was refused with `Host key verification failed`, because that host has no ssh key for it. Nothing about the page changed for this.
- Host: x86-64 Linux (Ubuntu 24.04), `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`, clang 18.1.3, `cc` (GCC 13.3.0), `pkg-config` 1.8.1, python3. On `PATH` at the start: **no** `file`, `meson`, `ninja`, `zstd`, zig, `ld.lld` or aarch64 C compiler.
- The missing host tools were fetched without root, unpacked from the distribution's own packages into a scratch directory and put first on `PATH`: `file` 5.45, `meson` 1.3.2 (run from the unpacked Python package, with its `dist-packages` on `PYTHONPATH`), `ninja` 1.11.1, `zstd` 1.5.5. `file` needs two extra packages of its own: `libmagic1t64` for `libmagic.so.1` and `libmagic-mgc` for the compiled magic database. Without them it installs, starts, and then fails on every file it is asked about (`could not find any valid magic files!`), which is a trap worth knowing: it fails *after* a long build, at the script's last step.

| Step as written | Result (observed 2026-12-08) |
| --- | --- |
| 2, `git clone`, `git status --short`, `git rev-parse HEAD` | Worked as written, except the clone URL (above). |
| 2, `sh scripts/check-all.sh` | Run as `sh scripts/check-all.sh --keep-going` (the default stops at the first failure; the flag was added to see every step). **Exit 1** after 3 m 5 s: 26 steps passed — `cargo fmt`, `cargo clippy`, `cargo test`, both `thumbv7em-none-eabihf` builds, and the lint and script-test steps — and three failed: `script test check-test-data`, `lint check-fixture-provenance`, `lint check-test-data`. All three fail the same way in an untouched checkout of the same commit, so they are pre-existing on this tip and not caused by this walk-through; the files they name belong to other work. |
| 3, `scripts/cross-aarch64.sh` | Worked as written, **exit 0** in 16.7 s. The active toolchain had no musl target, so the script ran `rustup target add aarch64-unknown-linux-musl` itself (`toolchain: rustup`) and linked with the toolchain's `rust-lld`. Cold cargo registry: the index was updated and crates downloaded. Artefacts `target/aarch64-unknown-linux-musl/release/examples/probe` and `target/aarch64-unknown-linux-musl/release/drm-harness` (cargo: 6.22 s and 6.92 s). `file` was **not** on `PATH` for this run and the script still exited 0, checking both through the ELF header: `ELF 64-bit LSB executable, ARM aarch64 (from the ELF header; file(1) not installed)`. Run again with `file` on `PATH`: both `ELF 64-bit LSB executable, ARM aarch64, version 1 (SYSV), statically linked, not stripped`. |
| 3, `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` | Worked as written, exit 0. |
| 3, `scripts/build-dlm-aarch64.sh <DEPS_DIR>` | Worked as written with an absolute `<DEPS_DIR>`; `GIT_CONFIG_GLOBAL=/dev/null` was not needed (no client certificate in that host's git config). Route 6 was chosen by the script itself — `clang --target=aarch64-linux-gnu`, a Debian arm64 glibc sysroot, GNU `ld` for aarch64 — and it fetched and unpacked the Debian packages into `<DEPS_DIR>/aarch64-toolchain` on its own. The three pinned sources were fetched by hash from their real servers on the first attempt. **Exit 0**: pins printed `68c48758c46d`, `25dec5b91fe4`, `62ce93ceb713`; `out/bin/drm-lease-manager` and `out/bin/dlm-client-test` `ELF 64-bit LSB executable, ARM aarch64, version 1 (GNU/Linux), statically linked, for GNU/Linux 3.7.0, stripped`; `out/lib/libdlmclient.a`, `out/lib/libdrm.a`, `out/lib/libtoml.a`, `out/include/libdlmclient/dlmclient.h`. The only compiler warning is the known `usage()` format warning in upstream `main.c`. meson 1.3.2 was enough for both projects. The **first** attempt (25 s, before `file` had a magic database) compiled, linked and installed everything and exited 1 only at the script's last `file` line — the trap in the setup above; the rerun passed in 3.8 s. |

Not run, and why:

- Sections 4 to 7 (deploy, run, restore, master-descriptor variant): board work, outside this walk-through.
- The zig route of the daemon build: zig was not on that host and was not fetched. Nothing was wrong with it — the script's own order chose route 6, which is the documented fallback. `docs/dlm-aarch64.md` records the plain zig route passing on 2026-12-07.
- A cold run of both scripts together from an empty dependency cache was not measured: the daemon rerun reused the sources and the toolchain the first attempt had fetched, so its 3.8 s is not a cold figure.

### Host walk-through, zig route, observed 2026-12-08 (second record of that day)

**Host only; cross-build only.** Sections 4 to 7 (deploy, run, restore, master-descriptor variant) were **not run**: no board was touched, and nothing below is hardware evidence. Follows the "Not run" bullet above, which left the zig route unexercised by this page.

Setup (observed 2026-12-08): fresh `git clone` of this repository into a scratch directory outside it (from the local repository, not over the network), `git status --short` empty, `git rev-parse HEAD` = `3cb1467560e7b5be7580f0a9638e4ab64328bfdf`. Host: x86-64 Linux (Ubuntu 24.04) with `libc6-dev` installed, `rustc`/`cargo` 1.100.x with only the host and `thumbv7em-none-eabihf` targets, `pkg-config`, python3. No `file`, `meson`, `ninja` or zig at the start. Fetched without root into the dependency cache: zig 0.13.0 (`ziglang.org` x86-64 Linux tarball), and `meson` 1.3.2, `ninja` 1.11.1 and `file` 5.45 (with `libmagic1t64` and `libmagic-mgc`) unpacked from the distribution's packages. `meson` ran with its `dist-packages` directory on `PYTHONPATH`; `file` with `LD_LIBRARY_PATH` and `MAGIC` set to the unpacked library and `magic.mgc`.

| Step as written | Result (observed 2026-12-08) |
| --- | --- |
| 2, clone, `git status --short`, `git rev-parse HEAD` | Worked as written, except the clone source (above). |
| 3, `scripts/cross-aarch64.sh` | **Exit 0**, 1 m 52 s wall time including `rustup target add aarch64-unknown-linux-musl` (done by the script) and a cold dependency download; cargo's own build time 32.4 s. Artefacts `target/aarch64-unknown-linux-musl/release/examples/probe` and `target/aarch64-unknown-linux-musl/release/drm-harness`. With `file` on `PATH`, each: `ELF 64-bit LSB executable, ARM aarch64, version 1 (SYSV), statically linked, not stripped`. |
| 3, `scripts/build-dlm-aarch64.sh <DEPS_DIR>` (absolute, run with `bash`) | **Failed**, exit 1 after 34 s, at the libdrm configure step. The script chose the plain zig route (`cross toolchain: zig cc -target aarch64-linux-musl (musl, -static)`). meson 1.3.2 then stopped with `Unable to get clang pre-processor defines`: its probe `zig cc -target aarch64-linux-musl -D_GNU_SOURCE -include string.h -E -dM -` read the host `/usr/include/string.h` and died on `'bits/libc-header-start.h' file not found`. No `out/` directory of the daemon build was produced, so no daemon artefact was checked. |

Reproduced by hand (observed 2026-12-08): the same `zig cc ... -include string.h -E -dM -` with empty stdin fails the same way, while without `-include string.h` it prints the 400 predefined macros. **Inferred, not measured:** the failure depends on this host having `libc6-dev` in `/usr/include`, which would explain why the 2026-12-07 and 2026-12-08 zig-route runs in `docs/dlm-aarch64.md` passed on another host; that host's header state was not checked here, and removing `libc6-dev` was not tried. The script was not changed by this walk-through. The route-6 fallback (no zig on `PATH`) was not run in this record; its pass is in the record above.

So after this record the page's statement that the plain zig route builds the daemon holds only for the host in `docs/dlm-aarch64.md`; on a host with a glibc `libc6-dev` it **failed** (observed 2026-12-08, one run, one host).

**Note, 2026-12-08 (added after the record above, which is unchanged):** the cause was found and fixed in `scripts/build-dlm-aarch64.sh`. The record's meson 1.3.2 cannot drive zig's linker (the route now needs meson >= 1.6.0 and falls through to the next route with a message otherwise), and the compiler flags moved into the cross file's `c_args`, so the `libc6-dev` explanation marked inferred above is superseded. See the section "zig route and the host's libc6-dev" of `docs/dlm-aarch64.md`, which holds the dated rebuild results.

### Host rerun of the plain zig route with meson >= 1.6, not rerun (2026-12-08)

**Not rerun by this page.** The host that edited this section had no zig, ninja or meson on `PATH` (observed 2026-12-08), so the plain zig route was not run again here and no `file` output exists for it in this section. Rebuild results with meson >= 1.6 are in `docs/dlm-aarch64.md` (observed 2026-12-08), not copied here. Not covered: sections 4-7 (deploy, run, restore, master-descriptor variant); no board was touched.

Where this page was wrong or unclear (fixed above):

1. **Section 1 and section 3, wrong:** they said `scripts/cross-aarch64.sh` needs `file` and exits 127 without it. It has had an `od`-based ELF-header fallback since commit `58586583fd04f71f86b65d32131abf8b0f33929c` (2026-12-04) and exits 0 without `file`, observed 2026-12-08. Both texts now say so.
2. **Section 3, overstated:** the closing check does not require "statically linked", with or without `file` — it only requires an ARM aarch64 executable. Now stated.
3. **Section 3, stale:** "the plain zig route has not been re-run since the fix by this page (not measured)" — it was, on 2026-12-07 (`docs/dlm-aarch64.md`). Now points there.

## 9. Walk-through on the board

**Observed 2026-11-28**, once, on the Verdin iMX95 of the farm (Reference Multimedia Image `TDX Wayland with XWayland 7.8.0+build.17 (scarthgap)`, kernel `6.6.157-7.8.0`, driver `imx95-dpu`). Commit `e766b4dbb35d08df34c428e4f2ff491c808b2443`. Host: x86-64 Linux, `rustc 1.99.0 (b940084d7 2026-09-28)`, `cargo 1.99.0`, meson 1.12.1, clang 23.1.6 (route 6: Debian arm64 sysroot fetched fresh by the script). The picture was checked through a camera looking at the panel.

### Verdict lines

| Check | Result (observed 2026-11-28) |
| --- | --- |
| cross-build ok | **yes**. `scripts/cross-aarch64.sh` exit 0: `probe` and `drm-harness` `ELF 64-bit LSB executable, ARM aarch64, version 1 (SYSV), statically linked, not stripped`. `scripts/build-dlm-aarch64.sh <absolute DEPS_DIR>` exit 0, pins printed `68c48758c46d…`, `25dec5b91fe4…`, `62ce93ceb713…`. `drm-lease-manager` and `dlm-client-test`: `ELF 64-bit LSB executable, ARM aarch64, version 1 (GNU/Linux), statically linked, for GNU/Linux 3.7.0, stripped`. The first daemon build failed (relative `<DEPS_DIR>`, section 3); the rerun with an absolute path passed. |
| deploy ok | **yes**. `probe`, `drm-harness`, `drm-lease-manager`, `dlm-client-test` and `dlm.toml` (planes 31, 51) in `/tmp`; `file` on the board says the daemon is static aarch64; `--help` exit 0; `probe --raw` exit 0 with Weston running, planes 31 (primary) and 51 (overlay) on CRTC 39. |
| lease granted | **yes**. `/tmp/lease-dlm` held `hwlayer` and `hwlayer.lock`; `dlm-client-test hwlayer` printed `crtc-id: 39`, `connector-id: 41`, `plane-id: 51`, exit 0. |
| harness `two-planes` (`--seconds 30`) | `VERDICT two-planes PASS 2 buffers on planes 31,51 (bottom,top)`, exit 0. `assign` layer 0 → plane 31 primary 1280x800 at 0,0; layer 1 → plane 51 overlay 640x400 at 320,200. `commit … validate_us=194 commit_us=17296`. |
| harness `rotate` (`--frames 1800`) | `VERDICT rotate PASS 1800 frames, 3 buffers per plane, 3598 releases in order, 0 dropped, 0 missed vblanks` (observed 2026-11-28), exit 0. Latch interval median 16 667 µs (observed 2026-11-28; p99 16 882), submit-to-latch median 11 296 µs (p99 11 645), validate median 136 µs (p99 252). |
| camera confirms picture | **yes**. During the `two-planes` hold the panel showed a full-screen blue layer with a white edge and a centred rectangle with a yellow edge, half the panel's width and height (`docs/wp5-demo/2026-11-28-dlmd-two-planes.jpg`). The rectangle's fill looks orange to yellow in the still; the harness fills it solid red (`tools/drm-harness/src/scenarios.rs`, read from source), so colour is not judged from this photo. Before and after the run the panel showed the image's Qt demo under Weston. |
| Weston restored | **yes**, after a fix of section 6. `weston.service`, `weston.socket` and `wayland-app-launch.service` were all `active` before the run and all `active` at the end. |
| /tmp cleaned | **yes**. At the end `/tmp` held only the entries it held before (`.ICE-unix`, `.X0-lock`, `.X11-unix`, `.XIM-unix`, `.automount-BOOT-mmcblk0p1`, `.font-unix`, four `systemd-private-*` directories); no `drm-lease-manager` or `drm-harness` process left. |

The display was taken from Weston at 10:43:42 UTC and Weston was active again by about 10:46 UTC (`wayland-app-launch.service` about a minute later). The display was shown only through the lease; no master-descriptor run (section 7) was made. Nothing was installed, no U-Boot or boot-area change, no reboot. Logs: `docs/wp5-demo/2026-11-28-dlmd-two-planes.header.txt`, `…-dlmd-two-planes.stdout.txt`, `…-dlmd-rotate.stdout.txt` (harness stdout; stderr held only ssh client warnings). The daemon log (`-v`) was empty when read with the daemon still running; it was removed with `/tmp` before the daemon stopped, so whether it logs anything at exit is not recorded.

### Where this page was wrong or unclear (fixed above)

1. **Section 6, wrong:** `pkill -TERM drm-lease-manager` matched nothing (`pkill: pattern that searches for process name longer than 15 characters will result in zero matches`). The daemon kept DRM master, and `display-owner start` then failed (`Job for weston.service failed …`). Weston came back after `kill -TERM $(pidof drm-lease-manager)`, `systemctl reset-failed weston.service`, `systemctl start weston.service`, and `wayland-app-launch.service` after `systemctl start wayland-app-launch.service`. Section 6 now uses `pidof` + `kill` and says what to do after a failed start.
2. **Section 3, unclear:** `<DEPS_DIR>` must be absolute (relative path: libdrm configure fails, `library 'rt' not found`). A half-made checkout with an empty `.git` stops the script with `No such remote 'origin'`; the farm's shared dependency cache had one under `drm-lease-manager/`, so this run used a fresh deps directory instead.
3. **Section 1/2, unclear:** the pin rule asked for "no change to docs/wp5-demo.md after `df507ed`", but this page was added after `df507ed`. Now: use a commit that contains this page.
4. **Section 4, open point settled:** `probe --raw` runs while Weston owns the display.
5. **Section 5, unclear:** the "red rectangle" can look orange to yellow through the camera. Stopping Weston also stops `wayland-app-launch.service`, and busybox `fuser` rejects `-v`. Both are now noted.

### Deviations of this walk-through from the page (environment, not the page)

- `git clone` from the remote and `cd` into `$TMPDIR` were refused by the task sandbox. The run used the task's own fresh clone of the repository at `e766b4dbb35d08df34c428e4f2ff491c808b2443`, with `git status --short` empty. Its `target/` was not empty before the run, so the cross-build timings are not cold-build figures and are not given.
- `scripts/imx95-session.sh` (which runs its own `ssh`) was refused by the task sandbox. Each subcommand was done by hand with the same remote commands the script runs (`scripts/imx95-session.sh`, read from source): `deploy` = `scp` of `probe` and `drm-harness` to `/tmp` with the `/tmp/imx95-session.files` record; `display-owner stop/start` = the `unit=`/`was=` record in `/tmp/imx95-session.display`, `systemctl stop/start weston.service`, wait for `active`; `run` = the same header fields and stdout/stderr files; `cleanup` = remove the recorded files. So the script itself was not exercised on the board here.
- `scripts/check-all.sh` was not rerun (host checks; section 8 and CI cover them).

### Second walk-through, 2026-12-03: lease route PASS, board restored

**Observed 2026-12-03**, once, from this page as it stood at commit `74e350181cdeb57eccd52216e4c2175fa11728c3` (that copy did not yet have the 2026-11-28 corrections above). Board time 17:16 to 17:26 UTC (about 10 minutes; the item's limit was 60). Panel content: **not measured** (no camera or capture; the PASS lines come from the harness, which checks commits and releases, not pixels).

Setup (observed 2026-12-03):

- Checkout: commit `74e350181cdeb57eccd52216e4c2175fa11728c3`, `git status --short` empty. A fresh clone was refused by the task sandbox; the task's own clean clone of that commit was used.
- Host: x86-64 Linux, `rustc 1.100.1 (20ddd0171 2026-11-25)` (stable; `scripts/cross-aarch64.sh` added the musl target itself, `toolchain: rustup`). The host had no `file`, `meson`, `ninja`, zstd, `ld.lld` or aarch64 C compiler; fetched without root into the dependency cache and put first on `PATH`: zig 0.13.0, meson 1.6.1 (run from its source tarball), ninja 1.12.1, and `file` 5.45 unpacked from the distribution's packages.
- Board: the Verdin iMX95 of section 1, kernel `6.6.157-7.8.0`, `TDX Wayland with XWayland 7.8.0+build.17 (scarthgap)`, `weston 12.0.4`, driver `imx95-dpu`, one connector `LVDS-1`.

Step 0, board state before the run (observed 2026-12-03, after an earlier walk-through item had been cancelled): `weston.service`, `weston.socket` and `wayland-app-launch.service` active; Weston running; no `drm-lease-manager`, `drm-harness` or `probe` process; `/tmp` held only system entries (no demo file). Nothing had to be restored or removed.

| Step | Result (observed 2026-12-03 unless marked) |
| --- | --- |
| 3, `scripts/cross-aarch64.sh` | First attempt exit 127: both binaries built, then `file: command not found` (host lacked `file`). With `file` on `PATH`: exit 0, `probe` and `drm-harness` each `ELF 64-bit LSB executable, ARM aarch64, version 1 (SYSV), statically linked, not stripped`. |
| 3, `scripts/build-dlm-aarch64.sh <DEPS_DIR>` (absolute, with `GIT_CONFIG_GLOBAL=/dev/null`) | Route selected: zig. Plain zig route **failed**: `lease-server.c:85: call to undeclared library function 'strerror'`. With `DLM_CC="zig cc -target aarch64-linux-musl -include string.h"` libdrm failed (`strdup` undeclared, feature macros). With `DLM_CC="zig cc -target aarch64-linux-musl -D_GNU_SOURCE -include string.h" DLM_AR="zig ar" DLM_STRIP=true`: exit 0, pins printed `68c48758c46d93c8e83abb2fb1ec168fa13d1a53`, `25dec5b91fe4d2638787d033a0b22b6c1dc145e0`, `62ce93ceb713dc49909d0fef1411f9d37bef83f2`; daemon and `dlm-client-test` `ELF 64-bit LSB executable, ARM aarch64, version 1 (SYSV), statically linked, with debug_info, not stripped` (musl, not stripped, unlike the 2026-11-28 glibc build). |
| 4, deploy | `scripts/imx95-session.sh deploy` as then written: `Permission denied` (the script was mode 644 in git at that commit; it is executable since commit `7c2fe36`); `bash scripts/imx95-session.sh deploy`: `deployed: probe drm-harness`. `scp` of daemon and test client: exit 0. |
| 4, config, `--help`, `probe --raw` | `dlm.toml` written as in section 4; `drm-lease-manager --help` printed its usage. `probe --raw` ran **with Weston active**: `KEPT output=0 crtc=39 primary=31 overlay=51,59,67,75,83`, so planes 31 and 51 were right (`docs/wp5-demo/2026-12-03-probe-summary.txt`). `display-owner status`: `unit=weston.service active=active`. |
| 5, `display-owner stop` | `was=active`, `after stop: inactive` (systemd warned that `weston.socket` stays active). BusyBox `fuser: invalid option -- 'v'` usage message, as noted in section 5. |
| 5, daemon and `dlm-client-test hwlayer` | Socket dir held `hwlayer`, `hwlayer.lock`; client printed `crtc-id: 39`, `connector-id: 41`, `plane-id: 51`, exit 0, as expected. Daemon log: one DEBUG line (`docs/wp5-demo/2026-12-03-dlm-daemon.log.txt`). |
| 5, `dlmd-two-planes` | Exit 0. `VERDICT two-planes PASS 2 buffers on planes 31,51 (bottom,top)`, as expected. Layer 0 on plane 31 1280x800, layer 1 on plane 51 640x400 at 320,200; `validate_us=145`. (`docs/wp5-demo/2026-12-03-dlmd-two-planes.*`) |
| 5, `dlmd-rotate` | Exit 0. `VERDICT rotate PASS 1800 frames, 3 buffers per plane, 3598 releases in order, 0 dropped, 0 missed vblanks`, as expected. Latch interval median 16 667 µs, submit-to-latch median 11 267 µs, validate median 142 µs (2026-11-27: 16 668, 11 303, 140). (`docs/wp5-demo/2026-12-03-dlmd-rotate.*`) |
| 5, second client refused | **Not run** (optional check, skipped to keep the lease short). |
| 6, stop daemon | The old `pkill -TERM drm-lease-manager` line **matched nothing** (`pattern ... longer than 15 characters`), the same as on 2026-11-28; the daemon kept running and `display-owner start` then failed: `weston.service NOT active after 30 s: failed`. Recovered: the daemon was stopped with a `pkill -f` that also ended its own ssh shell (hence the note in section 6); `pidof` then printed `none left`. |
| 6, restore | Second `display-owner start`: `weston.service is active again`. `wayland-app-launch.service` was inactive and was started with `systemctl start`, as section 6 says. Final: `weston.service`, `weston.socket`, `wayland-app-launch.service` all `active`, Weston running, no demo process, `/tmp` with the same entries as at step 0. |
| 7, master-descriptor variant | **Not run** (the lease route is the demo; the display was shown only through the lease). |

Not shown by this run: the picture on the panel, a cold download of the cargo registry, and the 2026-11-28 glibc route of the daemon build. Nothing was installed, no U-Boot or boot-area change, no reboot.

Later the same day (observed 2026-12-03, 19:45 UTC), when this record was re-applied to `main`, a read-only check found Weston active and `/tmp` clean, but `wayland-app-launch.service` inactive: its journal shows it was stopped at 17:58 UTC, after this walk-through had restored it at 17:25, by other work on the board, which restarted Weston without it. It was started again with `systemctl start wayland-app-launch.service` and all three units were `active` afterwards.
