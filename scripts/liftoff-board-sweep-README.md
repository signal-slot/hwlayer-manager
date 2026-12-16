# liftoff-board-sweep.sh

Batch wrapper around `scripts/liftoff-board-run.sh`. `liftoff-crosscheck sweep` writes one xcheck file per family and chunk (`<topology>.<origin>.<family>.<chunk>.xcheck`) into `DIR/<topology>/`; the runner takes one file. This script runs the runner once per file.

## Usage

```sh
BOARD_SSH='<ssh options and target>' [BOARD_SUDO='sudo -n'] \
scripts/liftoff-board-sweep.sh --sweep-dir DIR --out DIR \
    --bin-dir DIR --device /dev/dri/cardN [--iterations N] [--display-unit NAME] [--dry-run] [...]
```

- `--sweep-dir DIR`: the sweep output directory of one topology, outside the repository. Only `*.xcheck` files directly in it are used, in `LC_ALL=C` sorted order; subdirectories (such as `findings/`) are never read or written.
- `--out DIR`: result root; chunk `X.xcheck` goes to `DIR/X/` (the runner's `result.txt`, `liftoff.out`, `summary.txt`, ...).
- Every other option, with its value, is passed to the runner unchanged and in order (`--bin-dir`, `--device`, `--iterations`, `--display-unit`, `--dry-run`, and options the runner learns later such as `--timeout-ns`). `--frames` is refused: the wrapper sets it per chunk.
- `LIFTOFF_BOARD_RUN`: the runner to call (default: `liftoff-board-run.sh` next to this script); the host test sets it to a stub.

## Behaviour

- One runner call per chunk. Its output is shown under `== chunk NAME`.
- The wrapper stops after the first chunk whose runner output has no `restore: ok` line (a missing line counts as not ok). A chunk with `run: FAILED` but `restore: ok` does not stop the sweep; the board is in its original state.
- It ends with the per-chunk verdict lines and two final lines:

```
restore: ok|FAILED   every chunk run was restored
run: ok|FAILED       every chunk run succeeded (and none was skipped by a stop)
```

Exit 0 when both are ok, 1 when only `run` failed, 3 when `restore` failed, 2 for argument errors.
Chunks after a stop are not run and are not listed; `run` is then `FAILED` too, because the sweep is incomplete.
- With `--dry-run` the runner prints its commands and creates nothing; chunk verdicts read `dry-run`, and the final lines are `ok` when every runner call exited 0.

No address, host name or serial path is written by this script; the runner scrubs the board login from its outputs.

Test: `bash scripts/liftoff-board-sweep.test.sh`.
