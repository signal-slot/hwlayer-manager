# WP5: what, if anything, could be offered to drm-lease-manager

Dated 2026-11-28. Item `wp5-dlm-offer` of plan #470. This is a list for the owner. **Nothing is sent, nothing is patched, and upstream was not contacted.** Nothing here promises that upstream would accept anything; whether any item is worth offering is the owner's decision.

Scope: contributions to `drm-lease-manager` itself (the AGL daemon and its `libdlmclient`), not to libliftoff or Weston. The repository's own code (`composition_core::advise`, `DriverProfile` data) is not offered here; it is the subject of `docs/wp5-proposal.md`.

## What this repository has on drm-lease-manager

| Fact | Tag | Where |
| --- | --- | --- |
| Pinned source: `https://gerrit.automotivelinux.org/gerrit/src/drm-lease-manager`, commit `68c48758c46d93c8e83abb2fb1ec168fa13d1a53` (version 0.1.0, committed 2026-08-28, "Add DRM Lease Manager Configuration Guide") | read from source (2026-11-28) | `docs/dlm-aarch64.md`, `docs/third-party-licences.md` §3.1 |
| Licence `Apache-2.0` (the same as this repository); 29 `.c`/`.h` files carry the full header; `Copyright 2020-2021` or `2022 IGEL Co., Ltd.`; no `NOTICE`, no SPDX lines | read from source (2026-11-28), git fetch of the pinned commit | `docs/third-party-licences.md` §3.1 |
| `scripts/build-dlm-aarch64.sh` cross-built `drm-lease-manager`, `dlm-client-test` and `libdlmclient.a` for aarch64 on an x86-64 host | observed 2026-11-28 | `docs/dlm-aarch64.md`, "Build record" |
| The built daemon, run from `/tmp` on the Verdin iMX95 with Weston stopped, granted a lease on `LVDS-1` with planes 31 and 51; upstream's `dlm-client-test` received it; the harness composed two planes through it; a second client was refused while the first held the lease | observed 2026-11-27 | `docs/m1-imx95/lease-run.md` |
| The one-line daemon log and the missing `-v` output | observed 2026-11-27 (the buffering cause is inferred, not checked) | `docs/m1-imx95/lease-run.md` |
| Not on the tip: `docs/dlm-client-api-source.md` (item `dlm-client-api-read`, still in review). Candidates below that depend on the client interface are written from `docs/dlm-aarch64.md` only | not on the tip when written | |
| Not read: `lease-manager.c` (how planes and CRTCs enter the lease object) and the unit tests were never run (`-Denable-tests` off; fff's licence not read) | not measured / not read | `docs/dlm-aarch64.md`, `docs/third-party-licences.md` §4 |

Inbound licence of every candidate below: if it is a change to upstream files, it would be a derivative of Apache-2.0 files, so Apache-2.0 (as recorded, read from source). A new file would need a licence stated by the owner. Both match this repository's Apache-2.0. Whether upstream wants a sign-off or a CLA for drm-lease-manager was **not read**; `docs/agl-contribution-policy-read.md` is not on the tip.

## Candidates

"Have" means the repository has the material as observed or read-from-source. "Inferred" means only an inference supports it.

| # | Candidate | Kind | Have / inferred | Evidence (tagged) | Open owner decision |
| --- | --- | --- | --- | --- | --- |
| 1 | Fix the `getopt` string and `usage()` text in `drm-lease-manager/main.c`: the option string is `"vtkhcu:"`, so `-c` takes no argument and `-u` requires one, while the long options `--config` and `--enable-universal-plane` take arguments; `usage()` has a stray comma that makes `-h` print the wrong text | source fix (small) | **Have**: read from source | read from source (2026-11-28): `main.c:41-42`, `:46`, `:52-53` at the pinned commit. The garbled `-h` first line was also seen on the board, observed 2026-11-27. No patch was written or built | Whether to offer a patch at all. This repository has none; one would have to be written against a fresh fetch (not done here). Which behaviour upstream wants for `-c` is not known |
| 2 | Document in the configuration guide that a TOML parse error, a missing `lease` array or a missing `name` makes the daemon silently fall back to one lease per connector named `card<minor>-<connector>` | documentation | **Have**: read from source | read from source (2026-11-28): `parse_config()` returns 0 and the fallback in `doc/configuration-guide.md:76-90`, as recorded in `docs/dlm-aarch64.md`. Never triggered on a board | Offer text, or only keep it in this repository |
| 3 | Document the client wire protocol: `AF_UNIX` `SOCK_SEQPACKET`, one 4-byte request, a reply of one byte with one `SCM_RIGHTS` fd, refusal as EOF, release by message or by disconnect, the lock file, the directory that the server does not create | documentation | **Have**: read from source | read from source (2026-11-28): `docs/dlm-aarch64.md`, "libdlmclient wire protocol" (references to `dlm-protocol.c`, `lease-server.c`, `socket-path.c`, `dlmclient.c`). The repository's Rust client in `tools/drm-harness` speaks it and ran against the real daemon, observed 2026-11-27 (`docs/m1-imx95/lease-run.md`). Whether upstream already documents the protocol outside the source: not read | Whether a protocol note would be welcome; where it would live (Doxygen, `doc/`) is unknown |
| 4 | Note that the 1-byte reply payload is uninitialised (`send_lease_fd`, `dlm-protocol.c:122-149`), so a reader of the protocol must ignore it | source fix (tiny) or documentation | **Have**: read from source | read from source (2026-11-28), as above. No effect was seen on the board; the Rust client ignores the byte | Offer as a patch, a doc line, or drop it as cosmetic |
| 5 | Note that the compiled-in socket directory is a build-host path unless `localstatedir` is set, and that `DLM_RUNTIME_PATH` must be set at run time on a board; the server does not create the directory | documentation | **Have**: read from source and observed | read from source (2026-11-28): `meson.build:20-21`, no `mkdir` in `lease-server.c`. Observed 2026-11-27: the run created `/tmp/lease-dlm/hwlayer` and `hwlayer.lock` under `DLM_RUNTIME_PATH` (the directory was created by the session first, per the run record's command list) | Whether this is already in upstream's README (not compared) |
| 6 | Cross-build notes for aarch64: the five fixes the first run needed (no linker on the host; `--ld-path` only in link args because compile-only probes failed under `-Werror=unused-command-line-argument`; the meson install script's `install -d $DESTDIR/$1` fails without root with an absolute `var/run/drm-lease-manager`; `dlm-client-test` not installed by meson; stripping) | build notes | **Have**: observed | observed 2026-11-28: `docs/dlm-aarch64.md`, "Build record", on one x86-64 host with clang 22.1.8, meson 1.11.2 and a Debian trixie arm64 sysroot. Only the third fix (the install script) points at an upstream file; the others are about this repository's script and toolchain. Whether the install-script behaviour is a defect or a packaging expectation upstream: inferred, not checked | Whether a note or a meson change is wanted, and whether `scripts/build-dlm-aarch64.sh` itself (Apache-2.0, bash) is worth offering as a cross-build helper. It also fetches tomlc99 by hand because the tree has no `libtoml` wrap (read from source), which may be a gap upstream already knows |
| 7 | The `-v` output not appearing in a redirected file: possible missing flush | source fix (small) | **Inferred only** | observed 2026-11-27: only one `ERROR` line was in the redirected log; the stdout-buffering cause is inferred and was not checked in source or by a rerun | Do not offer until the cause is read from source. A test with line-buffering would settle it (not measured) |
| 8 | A client usage example for a non-C client (the Rust lease client of `tools/drm-harness`) | example | **Have**: observed, but in Rust | observed 2026-11-27: `--source dlm --lease hwlayer --dlm-dir ...` against the real daemon, `two-planes` and `rotate` passed (`docs/m1-imx95/lease-run.md`). Upstream's own `examples/dlm-client-test` is a C example read from source only by name. A Rust example fits upstream's tree only if upstream accepts non-C examples: inferred | Whether to offer it at all. It would also tie the project's harness code to a second upstream |
| 9 | Test data: a board-checked TOML config (`[[lease]] name = "hwlayer"`, `connectors = ["LVDS-1"]`, `[LVDS-1] planes = [31, 51]`) with the `-u` plane list and the observed lease contents | test data / example config | **Have**: observed, board-specific | observed 2026-11-27 on the Verdin iMX95 (`docs/m1-imx95/lease-run.md`, "What the lease exposes"). The plane numbers are kernel object IDs of that board and image, so they are not portable | Whether a board-specific config belongs upstream or only as an example in docs; the numbers would need a note |
| 10 | Unit tests for the option parser or for `parse_config()` fallbacks | tests | **Inferred only** | Nothing in the repository ran upstream's tests (`-Denable-tests` off, `check` and `fff` not used); upstream's existing test files are `lease-config-test.c` and `libdlmclient/test/` (listed in `docs/third-party-licences.md` §3.1, contents not read) | Not offerable from current evidence. Writing it needs a test build, which no item has done |
| 11 | A `NOTICE` or SPDX lines (upstream has neither) | licensing hygiene | **Have**: read from source | read from source (2026-11-28): no `NOTICE`, no SPDX line in any file (`docs/third-party-licences.md` §3.1). The copyright line is IGEL's; the `LICENSE` file names no holder | Probably not for this project to propose; listed so the owner can drop it |

## What is not a candidate

- A Weston lease route or any `wp_drm_lease_device_v1` change: this repository read AGL's Weston patches only in part (`docs/weston-imx-lease.md`, S8) and Weston's built-in lease support is a separate item.
- The i.MX95 specific plane list or the display driver behaviour: that is kernel/BSP territory, not drm-lease-manager.
- The coexistence question (a compositor on one connector, the daemon on another): a record exists in `docs/wp5-coexistence-survey.md`, but it says nothing about changes to the daemon.

## Summary

- Material this repository has from observation or source: candidates 1 to 6, 8, 9 and 11. Of these, 1, 4 and 6 would be patches or build changes; 2, 3, 5 and 9 would be documentation or data; 8 is a Rust example.
- Only inferred: 7 and 10.
- Nothing has been written as a patch against upstream, built, tested against upstream's tests or reviewed by upstream. The size and acceptability of any contribution is not measured.

## Decisions the owner still has

1. Offer anything to drm-lease-manager, or keep all of this in this repository (the lowest-effort option and the default if no decision is made).
2. If yes: which of the candidates, and whether as patches (needs a fresh fetch, a change written against the pinned commit, and a rebuild) or as issue reports.
3. Sign-off and AI-authored-change rules for AGL's Gerrit (`CONTRIBUTING.md` has no policy yet; AGL's rules were not read here).
4. Whether the aarch64 build script should be offered, given that it is shell, fetches Debian packages for route 6, and was only run on one host.
