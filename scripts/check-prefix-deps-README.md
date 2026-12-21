# check-prefix-deps

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

`sh scripts/check-prefix-deps.sh PREFIX BOARD-LIST` checks, on the host, that a cross-built
aarch64 prefix can find its shared libraries on the board. Host only; nothing runs on a board.

- Tool: `readelf` (binutils; `objdump` is also on the host image but is not used). Override with
  `READELF=...`; the script calls only `$READELF -d FILE` (NEEDED, SONAME) and `$READELF -V FILE`
  (version needs, `GLIBC_x.y`).
- ELFs are found by magic bytes under PREFIX. A soname the prefix provides itself (a file or symlink of
  that name, or a SONAME entry) counts as met. If `libc.so.6` is in the board list, `libm.so.6`,
  `libdl.so.2`, `libpthread.so.0`, `librt.so.1`, `libutil.so.1`, `ld-linux-aarch64.so.1` count as met
  (inferred: one glibc package).
- Board list: one soname per line, `#` comments. An optional second field `GLIBC_x.y` on a line
  (normally the `libc.so.6` line) is the highest glibc symbol version the board provides; without it
  glibc versions are not checked.
- Output: `MISSING-SONAME <so> (needed by <file>)` once per soname, `TOO-NEW-GLIBC GLIBC_x.y (needed by
  <file>; board provides up to ...)` once per too-new version, then `PREFIX-DEPS-OK` (exit 0) or
  `PREFIX-DEPS-MISSING <n>` (exit 1). Usage error: exit 2.
- Test: `sh scripts/check-prefix-deps.test.sh` (real fixture ELFs if a compiler is present, else a stubbed
  `READELF`).

## Board list `check-prefix-deps-ok3572-preflight.txt`

Every entry is **observed 2026-12-20** (a file name or string in the OK3572-C preflight of
[`docs/observed/ok3572-c-coexistence-2026-12-20.md`](../docs/observed/ok3572-c-coexistence-2026-12-20.md),
whose raw files are in the git history at `3ec4792b:docs/observed/ok3572-c-coexistence-2026-12-20/`): `libc.so.6`, `libdisplay-info.so.2`, `libdrm.so.2`,
`libinput.so.10`, `libpixman-1.so.0`, `libudev.so.1`, `libwayland-client.so.0`,
`libwayland-server.so.0`, `libxkbcommon.so.0`, `libglapi.so.0`, `libmali.so.1`, `libmali-hook.so.1`,
`librga.so.2`. The glibc version was **not measured** in the preflight, so the list carries no `GLIBC_`
field: the glibc check is off for this list until a board run measures it. Libraries the preflight did
not list (libevdev, cairo, libpng, libseat, libdlmclient, wayland-cursor, libgcc_s) are not on it: the
prefix must provide them or the check reports them (not measured on the board).
