# release-producer-board-run.sh

Runs ON the board (POSIX sh, busybox-compatible). Wraps one drm-harness
external-producer release-fence run and collects the raw directory.

    DISPLAY_GUARD=/path/to/display-guard.sh \
      release-producer-board-run.sh <harness-binary> <out-dir> -- <harness args...>

`DISPLAY_GUARD` defaults to `display-guard.sh` next to the script. `DRY_RUN=1`
prints the seven steps and touches nothing (no DRM, services or files).

Steps: (1) `environment.txt` (kernel, DRM driver names); (2) `<harness>
fence-caps` into `fence-caps.txt`; (3) `board-tmp-before.txt`; (4) guard
`stop` with the state file `/tmp/release-producer-guard.<pid>`; (5) harness
with the given args, stdout+stderr teed into `run-output.txt`, status in
`exit-status.txt`; (6) `dmesg.txt` (lines new since step 4); (7) guard
`restore` and `board-tmp-after.txt`. Layout follows
`docs/fences/out-fence-rpi4-2026-12-12/`.

Restore runs exactly once through a trap on EXIT, INT and TERM, whether the
harness succeeds, fails or is killed (the harness runs in the background so a
signal is handled at once and the harness is killed). Exit status is the
harness's, 130/143 after INT/TERM, 70 if only the restore failed, 1 if the
guard stop failed (the harness is then not run). The guard is only called
with `stop` and `restore`.

Test: `bash scripts/release-producer-board-run.test.sh` (fake harness and
guard; success, failure, TERM, dry run, lint). The script is not in the
default lists of check-board-scripts-posix.sh or check-busybox-sh.sh; the
test runs both on it explicitly.
