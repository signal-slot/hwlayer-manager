# check-no-farm-ids

Fails if a tracked file contains a farm identifier: a board address, host
name, serial/UART path, ssh target, MAC address or credential. It backs the
rule that no board addresses or credentials appear in files or commits.

## Usage

    scripts/check-no-farm-ids.sh [FILE...]

Run it from anywhere inside the repository; it changes to the top level
itself. It takes no options and reads no environment variables.
It is plain POSIX sh: `dash -n` parses it, and `sh`, `dash` or `bash` run it
with the same result.

- Without arguments it scans tracked files only (`git grep`), so an untracked
  file is not checked until it is added.
- With one or more FILE_OR_DIR arguments it scans only those files (tracked or not;
  paths are resolved against the current directory before the script changes
  to the top level). The same categories, allowlist, fixture table and
  `secrets-ok` marker apply and hits are printed as `file:line:text`. The
  built-in exclusions (the script itself, `Cargo.lock`, `scripts/testdata/`)
  do not apply to a file you name explicitly.
  A directory argument is walked recursively and every regular file under it is
  scanned (sorted; binary files such as `.jpg` are skipped by `grep -I`, as in
  `check-no-board-secrets.sh`); an empty directory is clean. A path that does
  not exist exits 2.

## What it rejects

Each category is reported under its own heading, as `file:line:text`.

| Category | Rejected |
| --- | --- |
| IPv4 address | four dot-separated numbers, not part of a longer dotted number |
| `.ts.net` name | any host name ending in the tailnet suffix (case-insensitive) |
| serial/UART path | a USB or ACM serial device node, or a path below the serial by-id or by-path directories |
| user@host ssh target | an `ssh` command line naming a login at a host (between `ssh` and the login only ssh arguments -- options like `-p`/`-i` and their values, ports, key paths -- may stand), or a bare login at a dotted host name |
| MAC address | six colon-separated hex pairs |
| credential | `password`/`passwd` followed by `=` or `:` and an unquoted or quoted value; `token` followed by `=` or `:` and a quoted string, or an unquoted opaque literal that mixes letters and digits (`abc123secret`, `abc123.secret`, a JWT) or has letters followed by `+` or `/` (`AbC+/9xyz`). Case-insensitive |

A credential is a name followed by a literal value. For `token`, identifiers
(`self.x`), calls (`ReadyToken(7)`, `size_of::<T>()`), types (`u64`,
`*mut u64`), hex numbers (`0xDEAD_BEEF`) and prose after `token:` ("no token:
complete") are not credentials. Known gaps: an unquoted all-letter token value
(`token=` followed by letters only), an unquoted all-digit value, and an unquoted value directly
followed by `(`, `:` or `<` are not caught; quote the value to be flagged.
A quoted token value, a quoted value inside `Some(...)`, a hex literal of 12 or
more digits and a password value still fail (see the test cases); a short hex
poison value such as `0xDEAD_BEEF` does not.

Not rejected, so no false alarms: loopback and unspecified addresses, the
RFC 5737 documentation ranges, board kernel/BSP version numbers that look like
IPs, documentation and noreply mail addresses, the commit-trailer address, a
systemd unit instance name (only with a .service, .socket, .target or .timer suffix, optionally followed by a full stop; a longer dotted host after the suffix is still rejected; without the suffix an ordinary login at a host is still rejected), the public upstream mailing-list address, the
public git remote login, Rust parameters typed as references, Rust Option-typed token fields and Some(identifier) assignments to a token field (a literal inside Some(...) still fails), two quoted non-secret examples in the `check-no-board-secrets` docs, the documentation placeholder login `user@host` (only without a domain; a login at a dotted host is still rejected), and placeholder
credential values (none, null, true, false, redacted, changeme and similar).
A prose sentence that merely mentions `ssh` and a login shape is not an ssh
command line either: a middle word between `ssh` and the login that ends in
sentence punctuation (`;` `,` `:` `!` `?`) ends it, so the prose sentence "ssh
targets; real user@host targets are different shapes" passes. Colons and quotes
inside a word do not end it, so `ssh -L 8080:localhost:80 <login>@<host>` and
`ssh -o 'ProxyJump=gw' <login>@<host>` are still rejected, as is a login written
directly after `ssh` or after real ssh arguments.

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
- systemd unit instance names (`modprobe@drm.service`, `getty@tty1.service`,
  `serial-getty@ttyS0.service`, `serial-getty@ttyAMA0.service`) are allowlisted by pattern;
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
