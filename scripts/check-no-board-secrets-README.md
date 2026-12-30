# check-no-board-secrets.sh

Fails when a branch adds board addresses, host names, serial or UART paths,
MAC addresses or credentials to a file or a commit message. It enforces the
project rule in `CONTRIBUTING.md` ("Board access and secrets"): such values
come from the environment at run time and stay out of the repository.
POSIX `sh`; needs `git`, `grep`, `sed`, `mktemp` and the usual POSIX tools,
plus `gzip` when there is a compressed file to scan. It reads the repository
and changes nothing.

## Usage

    scripts/check-no-board-secrets.sh [BASE_REF]
    scripts/check-no-board-secrets.sh FILE_OR_DIR...
    scripts/check-no-board-secrets.sh -- FILE_OR_DIR...
    scripts/check-no-board-secrets.sh --c7 BASE_REF [PATH...]

| Form | Meaning |
|---|---|
| (no argument) | Base is the first of `origin/main`, `main`, `refs/remotes/origin/HEAD` that resolves to a commit; the choice is printed to stderr. If none resolves, a **full scan** of `HEAD` runs: every line of every tracked file counts as added and every commit of `git rev-list HEAD` is scanned. |
| `BASE_REF` | Use this ref as given. A ref that does not resolve is exit 2. Any second argument is a usage error (exit 2). |
| `FILE_OR_DIR...` or `-- FILE_OR_DIR...` | Path form. If every argument is an existing regular file or directory, or the arguments follow a leading `--`, **every line** of each file is scanned with the same patterns, allowlist, exclusions and FIXTURES (matched on the path as given, without a leading `./`). A directory argument expands to every regular file under it, recursively and sorted (an empty directory scans nothing and exits 0). No commit message is scanned. Hits print as `kind: file:line: text`. Exit 0 clean, 1 hits, 2 if an argument after `--` is neither file nor directory, or if such an argument is mixed with others. A single argument that is neither is a `BASE_REF`. |
| `--c7 BASE_REF [PATH...]` | Opt-in mode that reproduces acceptance check c7 (below). `BASE_REF` is required (missing is exit 2, unknown ref is exit 2). Default `PATH`s: `README.md`, `CONTRIBUTING.md`, `docs/imx95-zephyr-feasibility.md`, `docs/imx95-zephyr`, `tests/board`. |

These are all the options the script parses; there are no environment
variables except `TMPDIR` (location of the scratch directory, default the
current directory).

## What is scanned

- Normal mode: the **added** lines of `git diff BASE_REF...HEAD` (three-dot;
  two-dot against the empty tree in full-scan mode) and every line of the
  messages of `git log BASE_REF..HEAD`. Existing content is not scanned.
- `--c7` mode: the added lines of `git diff BASE_REF -- PATH...` only (no
  commit messages).

## Compressed and binary files

- **`.gz` and `.tgz`**: decompressed with `gzip` and scanned with the same
  patterns, allowlist and exclusions. A hit prints as
  `kind: file.gz:line: text`, the line being that of the decompressed content;
  exclusions and FIXTURES match the path of the compressed file.
  - Path form: every such file named or found under a directory.
  - Diff form: every one added or modified between the base and `HEAD`, read
    with `git show HEAD:path`. A modified file is scanned **in full**, so an
    old line in it is reported too. The full-scan fallback reads every tracked
    one.
  - Limits: only the `HEAD` version is read, not one that a later commit of the
    branch replaced or removed. One level is decompressed (a `.tar` inside is
    scanned as bytes, member names and text included; other archive formats
    such as `.zip` or `.xz` are listed as not scanned).
- **A `.gz` that cannot be scanned** (corrupt, empty, trailing garbage, no
  `gzip` program, or, in the diff form, a name that git quotes) prints
  `check-no-board-secrets: cannot scan <path>: <reason>` on stderr and exits
  **3**, even if there are also hits (those are still printed).
- **Other binary files** (pictures such as `.jpg` and `.png`, also inside a
  `.gz`): one `not scanned (binary): <path>` line each on stderr. The exit code
  does not change, and there is no text recognition: look at pictures yourself.
  In the diff form only added or modified files are listed.
- **What counts as binary**: the file has a NUL byte and either has a known
  binary extension, or has an extension that is neither known binary nor known
  text and more than one tenth of its non-NUL bytes are control bytes. Known
  text files (`.txt`, `.log`, `.md`, `.json`, `.sh`, `.rs`, ...; the list is in
  `is_binary`) are always scanned.
- **NUL bytes** in scanned text: it is read twice, with the NULs deleted (finds
  a value split by NULs, so UTF-16 text too) and with each NUL read as a space
  (keeps the word boundary of a value that follows one). A line can therefore
  be reported twice, with the same file and line number.

## What it matches

Normal mode reports each hit as `kind: file:line: text` (commit messages
as `commit:<sha>:<line>`, always 12 sha digits whatever git's
abbreviation setting). Kinds:

| Kind | Matches |
|---|---|
| `ipv4` | a dotted quad of four numbers |
| `tty` | a serial device path under the tty device-node prefix, or a path under the serial by-id directory |
| `mac` | six pairs of hex digits joined by `:` or by `-` (one separator throughout) |
| `user@host` | a user name, an `@`, then a host name; a dotted host with a TLD or an IPv4 address is reported on any line, a bare host name only on a remote-command line (see "Bare prose" below) |
| `ssh-key` | a PEM `BEGIN ... PRIVATE KEY` header line |
| `secret` | one of five credential words (see the script header; any case), then `=`, then a literal value (see "What it allows") |

Bare prose: a bare `word@word` on a line without a remote-command word (the four named in the script header) is not reported. A bare host name counts only on a remote-command line.

`--c7` mode uses one case-insensitive pattern: a dotted quad, the tty device-node prefix,
a credential word, or an `@` followed by a name and a dot. It prints
`fail <file>: <line>` per hit, or `ok` when clean.

### What it allows

Each rule is narrow; the test checks that the nearest real secret is still
flagged.

- `ipv4`: lines containing the unspecified or loopback address; any
  dotted quad in `Cargo.lock` or under a `vendor/` directory (dependency
  versions look like addresses).
- `user@host`: the public git hosting clone user, `noreply` addresses and
  `Co-Authored-By` / `Signed-off-by` lines; GitHub Actions `uses:` step lines
  and the `actions/` version-tag shorthand; display modes, which are not ssh targets (`1920x1080@60Hz`, `WxH@60Hz`; a real host after `@`, dotted or not, is still reported) (width x height, `@`, refresh rate, with or without a trailing `Hz`, such as `WxH@N.NNNHz` or `WxH@HZHz`, or the `WxH` placeholder);
  a few literal placeholder spellings (`user@host`, and the same login
  truncated to `user@h` as a scan-report quote spells it; the spelling must
  end there, so a longer host name or a dotted domain keeps its flag) and
  any user at the whole word `host`, `HOST`, `hostname` or `HOSTNAME` (a host written `<...>`, `${...}` or `$VAR` never matches; a real-looking board name, a name merely containing "host" and a dotted host are still reported) and
  the reserved example domains; name-at-commit pins (hex only), device-tree
  unit addresses, `@N` / `@NN`, and systemd instance names; exact public mailing-list
  and archive domains; kernel mailing-list archive URLs with an `@` in the
  message id. The pin, unit-address and mailing-list rules do **not** apply
  to a line that mentions `ssh`, `scp`, `sftp` or `rsync`, so an ssh target
  stays flagged. A systemd unit instance written with its unit suffix
  (`getty@tty1.service`, `foo@bar1.socket`, `.target`, `.timer`; the same
  shape check-no-farm-ids.sh allows) is blanked on every line, ssh lines
  included: the instance part has no dot, so a dotted host name (even one
  ending in `.service`) is not blanked, and any other `user@host` on the line
  is still reported.
- `tty`: the rpmsg tty node (the RPMSG name) is not a UART; a virtual
  terminal path (`/dev/tty` followed only by digits, such as VT 7) is allowed.
  USB, ACM, by-id and by-path serial paths are still rejected, also on a
  line that has a VT path.
- `user@host`: also `@sha256:<digest>` image pins (the `@sha256:` part is
  blanked). DT node names (`protocol@12`, `@NN`) and the listed public
  mailing-list domains were already allowed (see above); a root login on an
  unlisted host is still flagged.
- `secret`: only literal values match, never identifiers, expressions or
  types. Three shapes: (1) a credential word, `=` with no space on either
  side, then a bare value (config lines, URL queries, shell assignments); (2) a credential word, `=` (spaces allowed), then a quoted
  literal of 4 or more characters; (3) `password` or `passwd` ` = ` and a bare
  word at the end of the line (only a letter or digit directly before the word
  hides it, so an env-style assignment to DB_PASSWORD still matches). Code
  such as `let token = size_of::<T>();`, `dc->tokens[i].token = token;` or
  `let mut token = 0xDEAD_BEEF;` does not match. Values starting with `$`, `<`
  or `{` (placeholders) never match in shape (2). This replaces the earlier
  ReadyToken blanking rules.
- Any line containing the marker `secrets-ok` (use sparingly, for documented
  non-board examples only).
- Not scanned at all: the script, its test and `scripts/check-no-farm-ids.sh`
  (they spell out the patterns), and the directory `scripts/testdata/`
  (fake fixture data).
- FIXTURES allowlist (exact paths, no globs, each with its reason in the
  script; a file of another name is still scanned in full):
  - `scripts/redact-board-log.sh`, `scripts/redact-board-log.test.sh`: the
    redactor spells out the patterns it removes and its test feeds it fake
    addresses, MACs, serials, UART paths and prompts.
  - `scripts/check-sow-risks.test.sh`,
    `scripts/board-run-bundle-scenarios.test.sh`,
    `scripts/metrics-page-skeleton.test.sh`: self-tests that plant a fake
    address or MAC to prove another checker or scrubber rejects it.
  - `scripts/scrub-kms-dump.test.sh`, `scripts/scrub-kms-dump-README.md`:
    the fake serial-bearing host name the scrubber must remove.
  - `scripts/check-commit-msg-secrets.sh`: sibling checker that spells out
    the credential regex.
  - `scripts/liftoff-report-lint-README.md`: explains that a four-part
    version string looks like an IPv4 address.
  - The `docs/replaced-drop-*.md` pages, `docs/replaced-drop-route-source.md`
    and `scripts/replaced-drop-run.test.sh` (added 2026-12-19): all quote the
    harness replaced-gate summary line, whose token field carries the
    readiness token's name in that scenario and matches the credential
    pattern. They are allowlisted per file and per text; the same text in any
    other file is still reported. (The captured `replaced-gate.log` files had
    entries too until they were removed from `docs/` on 2026-12-21.)
  Per-file, per-text FIXTURES entries (the same text elsewhere is reported;
  `scripts/check-no-farm-ids.test.sh` may carry its placeholder tailnet
  login, the literal board name under the tailnet suffix)
  are listed with their reasons in the script. A `commit:<sha>` entry (such
  as `commit:4ae432f`, whose message names the ttyS device family, not a
  device path, and `commit:561e91b`, whose message quotes a prose
  fragment that looks like a truncated login) is a sha prefix matched against the full sha, so it holds in
  any clone whatever abbreviation length git uses.
  `commit:5bfd504` is one more entry: its message quotes the source-citation
  placeholder (`file:line`, an at sign, `tag`) as prose; the `user@host`
  rule reads it as a login. The same text in another commit message or in
  any file is still reported.
  `commit:104b18a51006` (added 2026-12-13) allows the text `root@board-1`
  in that one message, a placeholder login quoted by another plan's commit
  whose message cannot be rewritten. The general placeholder rules are not
  widened: other `board-<n>` hosts are still reported.
  The cost: a real secret added to one of these files is not caught here.

## Exit codes

| Code | Meaning |
|---|---|
| 0 | clean (`clean (<range>)` on stdout, or `ok` in `--c7` mode) |
| 1 | at least one hit; hits are printed to stderr (stdout in `--c7` mode) |
| 2 | usage error, unknown base ref, or scratch file could not be created |
| 3 | incomplete scan: a `.gz` could not be decompressed, `gzip` is missing, or a changed file could not be read from git |

## Host test

    scripts/check-no-board-secrets-filearg.test.sh

Covers the path form (clean, hit, allowlisted line, `-- missing`, two files,
mixed arguments, directories (clean, hit, nested, mixed with a file, empty), and the unchanged BASE_REF form).

Main test:

    scripts/check-no-board-secrets.test.sh

Builds throwaway git repositories under `TMPDIR` and never touches the real
repository. The fake secrets are assembled from pieces so the test file stays
clean. It covers every kind above, each allowed shape and its nearest flagged
lookalike, commit-message scanning, `file:line` reporting, unknown base ref,
the no-argument base choice, full scan, the `--c7` mode (hits, usage errors,
path limit), compressed, binary and NUL-bearing files in both forms (the
`.gz` files are made at test time), and `scripts/check-no-farm-ids.sh`. It prints `ok` or `FAIL`
per case and exits non-zero if any case failed.

## Relation to the rules

- **`CONTRIBUTING.md`**, "Board access and secrets": the rule this script
  checks, and the script is listed under the local checks there. No board
  address, host name, serial or UART path, serial number or credential goes
  into a file or a commit.
- **Acceptance rule c7**: "no address-like, tty, credential or user-at-host strings
  in the diff since BASE_REF", as run by `scripts/check-m2-acceptance.sh`
  over the M2 documents and board apps. `--c7` reproduces that grep exactly,
  so a hit here is a hit there. It is stricter than the default mode (it has
  no allowlist), so a default-mode pass does not imply a c7 pass.
