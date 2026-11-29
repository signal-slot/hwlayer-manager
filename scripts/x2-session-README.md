# x2-session.sh

One board session on the Atmark Armadillo-X2, always in this order:

1. create a fresh `/tmp/x2-session.XXXXXX` directory on the board, copy the two
   helper scripts into it, and record the display state before
   (`x2-display-state.sh snapshot`);
2. select the DRM card by the by-path link `platform-display-subsystem-card`
   (default) or by `--driver NAME` (`drm-card-select.sh`), never `card1`;
3. copy the given aarch64 binaries (`--bin`) into that directory;
4. run the given command, with `{card}` replaced by the selected card path and
   `{dir}` by the board directory;
5. record the display state after and compare it with the one before; a
   difference is printed and makes the exit status 4;
6. always remove the deployed files (`x2-board-cleanup.sh`, then `rmdir`),
   also when a step failed or the script got INT/TERM/HUP (exit trap).

It never stops or starts a service.

## Usage

```
X2_SSH='ssh <dest>' scripts/x2-session.sh [--by-path NAME | --driver NAME] \
    [--bin FILE]... [--out DIR] -- COMMAND [ARG...]
```

`X2_SSH` is the command prefix that runs a shell on the board (word-split).
It comes only from the environment, so no address is stored in any file.
Files are copied through that same prefix (`cat > file`), so `scp` is not
needed. `--out DIR` receives `before.txt` and `after.txt` (default: a new
directory under `$TMPDIR`); the records hold no host name, IP or serial.

Example (harness, after the cross-build below):

```
X2_SSH='ssh <dest>' scripts/x2-session.sh \
    --bin target/aarch64-unknown-linux-musl/release/drm-harness \
    -- '{dir}/drm-harness' --help
```

Pass the card as the argument the program expects, e.g. `--card '{card}'`.

## Cross-build (host)

```
scripts/cross-aarch64.sh -p composition-drm-harness --bin drm-harness
scripts/cross-aarch64.sh -p composition-drm --example <name>
```

Outputs: `target/aarch64-unknown-linux-musl/release/drm-harness` and
`target/aarch64-unknown-linux-musl/release/examples/<name>`.

## Exit status

0 ok; 1 the command failed (its status is printed); 2 usage; 3 setup failed
(directory, state record, card selection or copy); 4 display state differs
after the run; 5 cleanup failed (files may remain; the directory is named in
the message). The first failure decides the code; cleanup runs regardless.

## Test

`scripts/x2-session.test.sh` runs the whole flow locally with a stub `ssh`, a
fake by-path tree and a fake `/proc` root. The test-only variables
`X2_SESSION_SELECT_EXTRA` (extra `drm-card-select.sh` arguments) and
`X2_SESSION_STATE_ARGS` (extra `x2-display-state.sh` arguments) carry those
fakes; do not set them on a real session.
