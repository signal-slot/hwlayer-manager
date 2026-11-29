# Splitting a board log into runs

A board log holds several runs back to back, mixed with kernel and shell
output. `composition_trace::runs` cuts such a log into runs. Facts below are
**read from source** (`src/runs.rs`, `tests/run_split.rs`) unless tagged.

## What it returns

`runs(text: &str) -> Runs<'_>` is an iterator over
`Result<Run<'_>, RunError>`. It borrows from `text` and needs `alloc`.

- `Run { first_line, records }`: `records` is a `Vec<(usize, Record)>`, each
  record with its 1-based log line number, in log order. `first_line` is the
  line of the first record.
- `RunError { line, error }`: the 1-based line and the `ParseError`. It
  implements `Display` as `line N: <error>`.

## How runs are delimited

- Every `hdr` record starts a new run; the run ends at the next `hdr` or at
  the end of the text (`seq` restarts at 0 with the header, per
  `docs/trace-format.md`).
- Trace lines before the first `hdr` form their own first run, which starts
  at that first trace line.
- A log with no trace lines yields no runs.
- CRLF line ends are accepted. A lone `\r` is not a line end, so such a log
  is one line and fails as a whole.

## Other lines and malformed lines

- Lines that do not start with the trace prefix are skipped silently,
  including a trace line with a time stamp in front of it.
- A line that starts with the prefix but is refused by `parse_line` yields
  one `Err` and ends the iteration. Runs yielded before it stay valid; the
  run being built at that point is dropped.
- Inferred: a caller that wants every run of a damaged log must cut the log
  itself, because the iterator does not resume after an error.

## Example

```rust
use composition_trace::{runs, Record};

fn count_events(log: &str) -> Result<Vec<usize>, composition_trace::RunError> {
    let mut counts = Vec::new();
    for run in runs(log) {
        let run = run?;
        let events = run
            .records
            .iter()
            .filter(|(_, rec)| matches!(rec, Record::Event { .. }))
            .count();
        counts.push(events);
    }
    Ok(counts)
}
```
