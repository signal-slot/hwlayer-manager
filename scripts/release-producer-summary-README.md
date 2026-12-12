# release-producer-summary.py

Reduces the log of `drm-harness --producers external` to one count line and
one verdict about the release-fence path (the `OUT_FENCE_PTR` sync_file sent
to the producer with `Released` as SCM_RIGHTS). Python 3, standard library
only. Counts only; it claims nothing about M1, M2 or M3 (portability
evidence only).

    python3 -I scripts/release-producer-summary.py LOG      # or on stdin

## Board command line

    drm-harness --producers external --device /dev/dri/cardN rotate --frames 600 --buffers 3 > run.log 2>&1

(options may come before or after the scenario; the harness parses both
forms, `main.rs` tests use `--producers external --device ... all`.)
`rotate` makes the most releases: every frame replaces one buffer per plane
(`--frames` default 600, `--buffers` default 3, at least 3). `all` also works
but spreads frames over many scenarios. The fence scenarios refuse
`--producers external` (`tools/drm-harness/src/main.rs:550-553`).

Capture **both** streams into one file (`> run.log 2>&1`, or `2>&1 | tee`):
records and VERDICT go to stdout (`record.rs`, `Record::emit` uses
`println!`); the producers inherit stdout, and their failures (for example
`buffer N released twice`) and harness errors go to stderr.

## Is OUT_FENCE_PTR requested on ordinary commits?

Yes, with no opt-in, whenever the output's CRTC lists the property: every
`Purpose::Commit` gets an `OutFenceRequest`
(`crates/composition-drm/src/outfence.rs:137-150`, called from
`attach_out_fence`, `outfence.rs:238-251`, used for each commit at
`crates/composition-drm/src/lib.rs:1402`). If the CRTC lacks the property
the request is `None` (error only when the output was marked required,
`outfence.rs:138`), so no release fence is made, `release_fences_passed_on`
stays 0, and this tool says BLOCKED. A release fence exists only for a
commit that was requested (`lib.rs:1431-1445`); `session.rs` `drain()` takes
it with `take_release_fence` per released producer-owned buffer.
Run `drm-harness fence-caps --device <card>` first to see the property.

## Records read (by name, `key=value`)

`producers` (`releases_passed_on`, `release_fences_passed_on`, `problems`),
`producer_exit` (`refused`), `release_fence` (`buffer`,
`signalled_on_receipt`), `release_fence_wait` (`buffer`, `signalled`,
`wait_us`), `release_fence_error`, any line containing `released twice`,
`VERDICT <scenario> PASS|FAIL|BLOCKED ...`. Buffer ids are chosen by the
harness, so they are unique across producers.

## Output

`release_producer_summary` with: `releases_passed_on`,
`release_fences_passed_on` (sent), `fences_received`,
`received_signalled_on_receipt`, `waits`, `waits_signalled`,
`waits_unsignalled`, `wait_us_max`, `wait_us_median` (upper middle),
`unwaited` (fence received, buffer not drawn again before the end: counted,
not a failure), `orphan_waits`, `release_fence_error`, `double_fence`
(a second fence for a buffer before a wait consumed the first),
`double_release`, `producer_refused`, `problems`, `scenario_verdicts`.
Then exactly one `RELEASE_PRODUCER_VERDICT PASS|FAIL|BLOCKED <reason>`.

## Verdict rule

- BLOCKED: fences sent is 0, or a scenario VERDICT is BLOCKED.
- PASS: sent > 0, sent == received, every wait signalled=yes, no orphan
  wait, no double fence or double release, `release_fence_error` 0,
  `problems` 0, at least one scenario VERDICT and all PASS.
- FAIL: anything else, including a missing `producers` line (cut-short run).

Exit: 0 PASS, 1 FAIL, 3 BLOCKED, 2 unreadable input or not a harness log.

## Test

    bash scripts/release-producer-summary.test.sh

Uses **synthetic** fixtures in `scripts/release-producer-summary-fixtures/`
(each starts with a SYNTHETIC header line); they are not board logs.
