# drm-harness revoke path between eee299cb and 73af7b2, read from source

Host-only source reading for plan #414 (item `a4-revoke-source`). No board was
used and no code was changed. Every claim is tagged **read from source** (a
line or diff I read in the repository) or **inferred** (reasoned from what I
read, not seen in the code or on a board). Anything that needs the board is
**not measured**.

Question: row A4 (lease-loss, `revoke --source kernel-lease`) of
`scripts/board-scenarios.sh` failed 4 of 4 on the STM32MP257F-DK on 2026-12-08
at `eee299cb` (`VERDICT revoke FAIL buffer 2 released after the revocation but
was not on screen`, `before_revoke releases=116 on_screen=3,6`,
`released=2,5,3,6`) and passed once on 2026-12-11 at `73af7b2`
(`releases=118` before the revoke, `released=3,6`). Which commit between the
two could explain the change?

## Revisions read

| Rev | Full hash | Role |
|---|---|---|
| `eee299cb` | `eee299cb22626a7807f754d96b645670665148ff` | failing run, 2026-12-08 |
| `73af7b2` | `73af7b213c66a3b8893e0e64a3e9f0e8ce26e57a` | passing run, 2026-12-11 |

- `eee299cb` is an ancestor of `73af7b2` (`git merge-base --is-ancestor`, rc 0). — read from source (git)
- `git log eee299cb..73af7b2` holds 280 commits; 27 of them touch
  `tools/drm-harness`, `crates/composition-drm`, `crates/composition-core` or
  `scripts/board-scenarios.sh`, listed below. — read from source (git)
- Every one of the 27 is an ancestor of `73af7b2` and not an ancestor of
  `eee299cb` (checked one by one with `git merge-base --is-ancestor`). — read from source (git)
- Commit dates are not a safe order: `70eb9fd8` is dated 2026-12-08 08:24 UTC,
  before `eee299cb` (09:11 UTC), yet it is **not** in `eee299cb`'s history.
  The ancestry check is the authority, not the date. — read from source (git)

## What the revoke scenario does

At `eee299cb` (`tools/drm-harness/src/scenarios.rs`, `revoke`):

- A frame loop calls `prepare` then `s.present(&layers)` for `frames` frames
  and adds the `Released` events of each `present` result to `releases_before`.
  — read from source
- After the loop it computes `on_screen` (buffers whose state is `Scanning`),
  emits `before_revoke` with `releases=releases_before` and `on_screen=`,
  optionally commits a pending frame for `--provoke pending-loss`, and then
  calls `s.revoke()` directly. — read from source
- After the revoke it runs `prepare(&mut s, frames, ..)`, the first
  `validate`, then loops `events.extend(s.drain()?)` until `DeviceLost`, then
  collects `released` from **all** events of that window. — read from source
- The verdict:

  ```rust
  if let Some(extra) = released
      ...
      .find(|b| !on_screen.contains(b) && !pending.contains(b))
  {
      ... "buffer {} released after the revocation but was not on screen",
  ```

  i.e. any `Released` in the post-revoke window for a buffer that is neither
  `on_screen` nor `pending` fails the row. — read from source (`scenarios.rs` at both revisions)

How `Session` queues events (same at both revisions):

- `Session::wait_presented` calls `split_at_end(self.drain()?, submission)`,
  returns the events up to and including the awaited `Presented`, and keeps the
  rest: `// Keep what followed the ending event for the next `drain`.
  self.pending.extend(rest);`. — read from source (`session.rs`)
- `Session::drain` starts with `let mut events = self.pending.drain(..).collect();`,
  so the next drain returns the kept events first. — read from source (`session.rs`)
- This keep-the-rest behaviour was added in `eec36c9f` (2026-12-03,
  "wait_presented keeps the events that follow the awaited one"), which **is** an
  ancestor of `eee299cb`. A4 passed on 2026-11-28 and 2026-11-29, before that
  commit (dates from `docs/stm32mp257-board-scenarios-2026-12-08.md`, which says
  A4 PASSed on those days). — read from source (git, docs)

## Commit table

All 27 commits of `eee299cb..73af7b2` touching the path, oldest first. "Revoke
effect" says whether the commit can change which buffers count as released
after the revoke. The first column's hashes resolve with `git show <hash>`.

| Commit | Subject (short) | Files touched (non-test) | Revoke effect |
|---|---|---|---|
| `a82a495f` | composition-drm test: reTerminal HVS5 downscale ladder | tests only | none — inferred (test-only diff, read from the file list) |
| `f34beb28` | composition-core tests: mcu_candidates comments | tests only | none — inferred (test-only) |
| `2e5b83d9` | trace-check failure-case tests | tests only | none — inferred (test-only) |
| **`70eb9fd8`** | **drain before revoke so A4's window holds only its own events** | `main.rs`, `revoke_drain.rs` (new), `scenarios.rs`, `session.rs` | **yes — best candidate** (below) |
| `a09355d2` | composition-drm host test, NanoPC-T6 flip/latch | tests only | none — inferred (test-only) |
| `bd79e332` | drm: fence_errors comment | test comment | none — inferred |
| `2cd0f9c8` | board-scenarios.sh: A4 before-revoke hook phase | `board-scenarios.sh` (+ README, test) | none for released/on_screen — inferred: it adds a hook phase and moves `hold-start`, the script does not change the harness's check (read from source: only `scripts/` files) |
| `81db6667` | `Session::reopen` never carries queued events across an engine swap | `session.rs` | **not on the A4 path** — read from source: `discard_pending` is called only in `reopen()`; `revoke` does not call `reopen` (inferred from the code I read in `revoke`, which has no `reopen` call) |
| `0c6bcd6b` | recovery: drain queued events before the loss | `recovery.rs`, `revoke_drain.rs`, `scenarios.rs` (recovery fn only) | none for A4 — read from source: the added call `drain_before_loss(&mut s)` is in `pub fn recovery` (row A6); it adds a test using `Fake` and makes `revoke_drain::tests` `pub(crate)` |
| `513e1770` | flush the `--trace` sink after every line | `trace.rs` | timing only — see below |
| `67331bc5` | move the disabled-sink test to its own binary | `trace.rs` (test move) | none — inferred |
| `de70eebc` | board-scenarios: fail a SIGTERM row without trace `lines=` | `board-scenarios.sh` | none — inferred (script-side trace check) |
| `839db75a` | modeset drains queued events before the switch | `modeset.rs`, `scenarios.rs` (modeset fn) | none for A4 — read from source: `drain_before_switch` is called only in `pub fn modeset` (row A5) |
| `2abbe1f0` | revoke `--pre-revoke-ms` holds with commits between before_revoke and the revoke | `main.rs`, `revoke_drain.rs`, `scenarios.rs`, `session.rs`, `wp0_later.rs` | none at the default — read from source: `pre_revoke_ms` defaults to 0 and `hold_committing` returns at once when `ms == 0`; with `ms > 0` it adds more commits, see below |
| `a778bfac` | board-scenarios: pass `--pre-revoke-ms` to A4 when a hook is set (`A4_PRE_REVOKE_MS`) | `board-scenarios.sh` | none unless a hook is set — inferred (the flag is passed "when a hook is set", per the subject) |
| `a8273ac4` | board-scenarios.sh: A4 trace count check counts the frames from the `--pr…` | `board-scenarios.sh` | none — inferred (script-side count check) |
| `5d83f336` | trace-check: seq continuity, single leading hdr | `trace.rs` | none — inferred (trace-check, not the verdict) |
| `55d77de2` | board-scenarios.sh: stop-kill trace check | `board-scenarios.sh` | none — inferred |
| `cf01827f` | `--provoke replaced` and caps-changed through a harness-owned backend wrapper | `main.rs`, `provoke.rs`, `provoked_backend.rs`, `scenarios.rs`, `session.rs` | none for A4 — read from source: the `scenarios.rs` diff adds `provoke_replaced`/`provoke_caps_changed` to the two-planes row; `revoke` is not in that diff |
| `c6caf860` | trace-samples: recovery.log follows current `--trace` output | test data | none — inferred |
| `cef34237` | board-scenarios.sh: picture hook in the provoked runs | `board-scenarios.sh` | none — inferred |
| `4b9f8cd3` | board-scenarios.sh: A3 TERM verdict, A1 lease evidence, default rows | `board-scenarios.sh` | none — inferred |
| `21a468fa` | board-scenarios.sh: `--provoke-replaced`, `--provoke-caps-changed` runs | `board-scenarios.sh` | none — inferred |
| `f7ae5ed1` | drm: keep the out-fence across the latch | `composition-drm/src/lib.rs`, `outfence.rs` | none — read from source: the diff removes `self.out_fences.latched(info.output)` and changes when an out-fence **file descriptor** is closed; it does not touch event emission or buffer state. Out of scope (plan 413) |
| `08a61ffe` | drm: vkms test, in-fence is an earlier out-fence | tests only | none — inferred |
| `9d94e456` | check-test-data: name six unlisted data files | docs/test data | none — inferred |
| `80ce58e5` | board-scenarios.sh: `--provoke-only` | `board-scenarios.sh` | none — inferred |

`crates/composition-core/src` has no commit in the range; only
`tests/mcu_candidates.rs` changed there. — read from source (`git log` and
`git diff --stat` for `crates/composition-core/src`: empty)

## Best candidate: `70eb9fd8`

**Commit message, read from source** (`git show 70eb9fd8`):

> Row A4 (the revoke scenario) failed on the reTerminal (CM4) and the
> NanoPC-T6 with "buffer N released after the revocation but was not on
> screen". This was a harness regression, not an engine finding.
>
> Cause: eec36c9f made Session::wait_presented stop at the awaited
> Presented and keep the events that followed it in the same batch in a
> pending queue, which the next drain() returns first. The Released of the
> buffer that the last frame replaced often comes right after that
> Presented, so it stays queued after the frame loop. revoke() did not
> drain before revoking, and its prepare() of the next frame drains only
> when a buffer is still busy, so the first drain() after the revocation
> returned the stale Released{N} together with the loss.

**Code change, read from source** (`tools/drm-harness/src/revoke_drain.rs`,
new in this commit):

```rust
pub fn drain_then_revoke<S: Revocable, T>(
    s: &mut S,
    between: impl FnOnce(&mut S, u32) -> Result<T, String>,
) -> Result<T, String> {
    let drained = releases(&s.drain()?);
    let value = between(s, drained)?;
    s.revoke()?;
    Ok(value)
}
```

and in `scenarios.rs` `revoke` at `73af7b2`:

```rust
let (on_screen, pending) = drain_then_revoke(&mut s, |s, drained| {
    releases_before += drained;
    ...
    Record::new("before_revoke")
        .field("releases", releases_before)
```

At `eee299cb` there is no drain between the frame loop and `s.revoke()`
(see `s.revoke()?;` right after the pending-loss block). — read from source

**Why this fits the numbers** (inferred, not measured):

- The queued `Released` events were drained at `73af7b2` into `releases_before`
  instead of the post-revoke window. Two such events would move
  `releases` from 116 to 118. The 2026-12-11 page says 118 before the revoke;
  the 2026-12-08 page says 116. — read from source (the two docs give the counts); the "two events" explanation is inferred
- The failing window `released=2,5,3,6` has two buffers (2 and 5) that are not
  in `on_screen=3,6`. These are what the check calls "not on screen". With the
  stale events drained first, the window holds only `3,6` (the on-screen pair,
  released by the loss), which matches `released=3,6` on 2026-12-11. — inferred
  (the buffer numbers fit; no run shows the queue contents)
- The commit's own regression test says that with the drain removed the window
  is `[Released(1), Released(2), DeviceLost]`, "the same as on the boards".
  — read from source (commit message); that it is the same mechanism on the
  STM32MP257F-DK is inferred
- The 2026-12-08 board page inferred that buffers 2 and 5 were "the commit
  still in flight when the lease was revoked (engine-side pending)". The source
  gives a different and more specific reading: they are `Released` events of
  frames that had already latched, kept in `Session::pending` by
  `wait_presented`. — read from source (page text vs `session.rs`); which one
  is right on the board is **not measured**
- The 4/4 failure at `eee299cb` and "deterministic, not a race" in the
  2026-12-08 page agree with a harness queue left in a fixed state after a
  fixed 60-frame loop. — inferred
- A4 passed on 2026-11-28 and 2026-11-29, before `eec36c9f` (2026-12-03) added
  the pending queue. — read from source (git, docs)

So the probable history is: `eec36c9f` introduced the stale-queue behaviour
(already in `eee299cb`), `70eb9fd8` fixed it (after `eee299cb`, before
`73af7b2`). — inferred, from the commit message and the code above

## Other candidates, and why they rank lower

- **`2abbe1f0` (`--pre-revoke-ms`).** It changes the same block: after
  `before_revoke` it holds, and then runs `releases_before += releases(&s.drain()?)`
  and recomputes `on_screen`. — read from source. At the default
  `pre_revoke_ms == 0`, `hold_committing` returns 0 at once, but the extra
  `drain()` and the `on_screen` recompute are inside `if o.pre_revoke_ms > 0`,
  so they do not run. — read from source. It can matter only if A4 is run with
  `A4_PRE_REVOKE_MS` set (`a778bfac`: "when a hook is set"); the 2026-12-11 page
  does not say a hook was set. — inferred (I did not re-read the page for this
  beyond the A4 row; the A4 repeat item should confirm the invocation)
- **`81db6667`, `0c6bcd6b`, `839db75a`.** They apply the same
  "take queued events before the switch/loss/swap" idea to `reopen`, A6 and A5,
  not to A4. — read from source (call sites: `reopen`, `recovery`, `modeset`).
  They show the fix pattern was applied to the other rows after A4, they do not
  change A4. — inferred
- **`513e1770` (flush trace after every line).** Each trace line is now written
  to the file at once. This adds a `write` per event on the harness thread and
  so shifts timing. — read from source (the diff replaces the 64 KiB buffer
  check with `sink.flush()` per line). It does not move events between the
  queue and the window; whether it shifts which events are already in the
  kernel queue when the revoke happens is **not measured**. The 2026-12-08 and
  2026-12-11 runs both used `--trace`, so both paid the cost of their own
  revision; the difference is the flush strategy. — inferred
- **`f7ae5ed1`.** Out-fence fd lifetime only (plan 413's area). — read from source
- All other commits: scripts, tests or other rows. — inferred (see table)

## What separates a code-caused change from a timing-caused one

The source reading predicts a **code** cause: at `eee299cb` the stale `Released`
events sit in `Session::pending` after the frame loop whatever the timing,
because `wait_presented` stops at the awaited `Presented` and an event that came
in the same `drain()` batch behind it is kept. If the event is behind
`Presented` in the same batch, that is a property of the batch, not of the
revoke instant. — inferred (from `split_at_end` usage; I did not read the
kernel's event ordering)

A **timing** cause would need a commit in flight at the revoke: a frame
committed but not yet latched when the lessor revokes, so its `Released`
arrives after the loss. The harness frame loop waits for every frame to be
presented (`present` returns after `wait_presented`), and `--provoke
pending-loss` is off by default, so the default A4 has no committed frame in
flight at the revoke. — read from source (`revoke` loop and `pending_pair` is
`None` without the provoke); that nothing else is in flight on the board is
inferred

What a board run would have to show (all **not measured**):

1. Run A4 at `eee299cb` and at `73af7b2` (and at `70eb9fd8^` and `70eb9fd8`)
   with `--trace`, the same number of times each.
2. Code cause: `eee299cb` and `70eb9fd8^` fail every run with
   `released` containing two buffers outside `on_screen`, and `70eb9fd8` and
   `73af7b2` pass every run with `releases` two higher in `before_revoke`
   (116 → 118 on the first pair of runs). The failing buffers would be the ones
   whose `Released` the trace shows **before** the lessor's revoke (trace
   `released` lines with `at` earlier than the revoke), i.e. already queued.
3. Timing cause: failures and passes would mix at one revision, `releases`
   in `before_revoke` would vary from run to run, and the trace would show the
   `Released` of buffers 2 and 5 **after** the revoke (a commit in flight).
4. Whether `513e1770` alone changes the outcome: run `70eb9fd8^` with and
   without its trace flush change. If `eee299cb` still fails 4/4, the flush is
   not the cause.

The A4 repeat page's main-only runs cannot separate the two: if all 20 or more
runs at `73af7b2`/main pass, that fits both a fix and a timing change. The
eee299cb runs (step 2 of the plan, only if a main run fails) would be the
informative ones; if no main run fails, running `eee299cb` and `70eb9fd8^`
would be needed to test the code reading. — inferred

## Verdict

- Best candidate: **`70eb9fd8`** "drm-harness: drain before revoke so A4's
  window holds only its own events". It changes exactly the code that decides
  which buffers count as released after the revoke, the commit message names
  this failure text, and the 116 → 118 / `2,5` dropping out fit. — read from
  source (the change and message); that it is the cause on the STM32MP257F-DK
  is inferred
- Secondary, much weaker: `513e1770` (timing) and `2abbe1f0` (only with
  `--pre-revoke-ms`). — inferred
- Not measured: anything about queue contents or event order on the board,
  whether the 2026-12-08 failure was this queue, and the runs listed above.
