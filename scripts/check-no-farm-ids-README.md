# check-no-farm-ids

Fails if a tracked file contains a farm identifier: a board address, host
name, serial/UART path, ssh target, MAC address or credential. It backs the
rule that no board addresses or credentials appear in files or commits.

## Usage

    scripts/check-no-farm-ids.sh [FILE...]

Run it from anywhere inside the repository; it changes to the top level
itself. It takes no options and reads no environment variables.

- Without arguments it scans tracked files only (`git grep`), so an untracked
  file is not checked until it is added.
- With one or more FILE arguments it scans only those files (tracked or not;
  paths are resolved against the current directory before the script changes
  to the top level). The same categories, allowlist, fixture table and
  `secrets-ok` marker apply and hits are printed as `file:line:text`. The
  built-in exclusions (the script itself, `Cargo.lock`, `scripts/testdata/`)
  do not apply to a file you name explicitly.

## What it rejects

Each category is reported under its own heading, as `file:line:text`.

| Category | Rejected |
| --- | --- |
| IPv4 address | four dot-separated numbers, not part of a longer dotted number |
| `.ts.net` name | any host name ending in the tailnet suffix (case-insensitive) |
| serial/UART path | a USB or ACM serial device node, or a path below the serial by-id or by-path directories |
| user@host ssh target | an `ssh` command line naming a login at a host, or a bare login at a dotted host name |
| MAC address | six colon-separated hex pairs |
| credential | `password`/`passwd` followed by `=` or `:` and an unquoted or quoted value; `token` followed by `=` or `:` and a quoted string, or an unquoted opaque literal that mixes letters and digits (`abc123secret`, `abc123.secret`, a JWT) or has letters followed by `+` or `/` (`AbC+/9xyz`). Case-insensitive |

A credential is a name followed by a literal value. For `token`, identifiers
(`self.x`), calls (`ReadyToken(7)`, `size_of::<T>()`), types (`u64`,
`*mut u64`), hex numbers (`0xDEAD_BEEF`) and prose after `token:` ("no token:
complete") are not credentials. Known gaps: an unquoted all-letter token value
(`token=abcdefgh`), an unquoted all-digit value, and an unquoted value directly
followed by `(`, `:` or `<` are not caught; quote the value to be flagged.
A quoted token value and a password value still fail (see the test cases).

Not rejected, so no false alarms: loopback and unspecified addresses, the
RFC 5737 documentation ranges, board kernel/BSP version numbers that look like
IPs, documentation and noreply mail addresses, the commit-trailer address, a
systemd unit instance name, the public upstream mailing-list address, the
public git remote login, Rust parameters typed as references, and placeholder
credential values (none, null, true, false, redacted, changeme and similar).
Also allowed (narrow entries, same blanking rule): a systemd template unit
instance, `name@instance` followed by `.service`, `.socket`, `.target` or
`.timer` (`getty@tty1.service`), ending at a non-name character so a host
label such as `.service.` inside a longer name is not allowed; a Rust field typed `token: Option<...>`; a
Rust assignment of `Some(...)` to a token field. A real login at a board or
an ssh target, and a token assigned a plain literal, stay flagged (see the
test cases). Fixture rows cover the code examples
quoted in the `check-no-board-secrets` README and script comments, and the
follow-ups fixture in `check-sow-risks.test.sh`.
Allowed text is blanked out of the line and the category is tested again on
the rest, so an allowed string never hides another identifier on the same
line.

Skipped lines and files:

- a line carrying the marker `secrets-ok` (same marker as
  `check-no-board-secrets.sh`; use sparingly, on deliberate fixtures);
- fixtures: a table in the script lists exact (file, text) pairs, such as the
  sample values in other scripts' tests; the same text in any other file is
  still reported. This includes the redaction and bundle scripts' own fixtures
  (`redact-board-log*.sh`, `board-run-bundle-scenarios.test.sh`,
  `check-sow-risks.test.sh`), each named by file and text with a reason in
  the table, never a glob over `scripts/`;
- systemd unit instance names (`modprobe@drm.service`, `getty@tty1.service`) are allowlisted by pattern;
- never scanned: the script itself, `Cargo.lock` and `scripts/testdata/`.

To allow something new, add a narrow entry with a reason to the allowlist or
fixture table in the script; do not widen an existing one.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | clean; prints `check-no-farm-ids: clean` |
| 1 | at least one match remains; every category with hits is printed |
| 2 | a FILE argument does not exist or is not a regular file (nothing is scanned) |

## Test

    bash scripts/check-no-farm-ids.test.sh

Both the script and its test also work when started as `sh` (dash on
Debian/Ubuntu): each re-executes itself under `bash` first, so
`sh scripts/check-no-farm-ids.sh` gives the same result and exit code as
`bash scripts/check-no-farm-ids.sh`.

Each case builds a throwaway git repository under `$TMPDIR` with a copy of the
script and one file, so the real repository is untouched. It covers every
category, the allowlist (including not hiding a second identifier), the
marker, fixtures per file and per string, the lockfile and `scripts/testdata/`
exclusions, tracked-only scanning and running from a subdirectory. Fake values
are assembled from pieces so the test file itself stays clean. It exits 0 when
every case prints `ok`.
