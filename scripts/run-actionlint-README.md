# run-actionlint

Runs a pinned [actionlint](https://github.com/rhysd/actionlint) on workflow
files, so a checker or CI step needs no preinstalled actionlint. It reads the
workflow files only; no device is involved.

## Usage

    sh scripts/run-actionlint.sh [CACHE_DIR [FILE...]]

- `CACHE_DIR` defaults to `${RUNNER_TEMP:-$TMPDIR}/actionlint`. A cache under
  `/tmp` or `/var/tmp` is refused.
- `FILE` defaults to `.github/workflows/vkms.yml`.
- Exit status is actionlint's own (0 clean, 1 findings). Setup errors exit 2.

## Pin

actionlint v1.7.12, `actionlint_1.7.12_linux_amd64.tar.gz` from
`https://github.com/rhysd/actionlint/releases/download/v1.7.12/`, sha256
`8aca8db96f1b94770f1b0d72b6dddcb1ebb8123cb3712530b08cc387b349a3d8` (matches
the release's checksums file). A download whose sha256 differs is deleted and
refused. A binary already extracted from a tarball with the pinned sha256 is
reused without downloading. Linux amd64 only; other platforms fail with a
clear message.

`ACTIONLINT_URL` (a `file://` URL works) and `ACTIONLINT_SHA256` override the
source and the pin. They exist for the offline test only; do not set them in CI.

## Test

    sh scripts/run-actionlint.test.sh

Offline: builds a fake tarball and checks that a sha256 mismatch is refused,
a match runs the binary and passes its status through, the cache is reused,
and a `/tmp` cache is refused.
