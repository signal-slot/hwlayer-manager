# redact-weston-log

`redact-weston-log.test.sh` runs the existing `redact-board-log.sh` over
synthetic Weston journal lines (`journalctl -u weston` format) and checks the
result. It changes no redactor; it records what the redactor misses.

Fixture: `redact-weston-log-fixtures/weston-journal.tmpl`. Identifiers are
`%NAME%` markers, filled in by the test at run time from fake values (host,
user, serial, two IPv4, IPv6, MAC), so no checked-in file holds an identifier
that `check-no-farm-ids.sh` flags.

The test checks, on the redacted output:

- each identifier class is gone, or is a listed gap (prints `GAP <class>`);
- `check-no-farm-ids.sh` finds nothing (or only lines of a gap class);
- Weston content survives: version string, plane ids and formats, unit and
  `weston[pid]:` prefixes, output and mode lines, `/run/user/1000/wayland-1`.

Run: `sh scripts/redact-weston-log.test.sh`. Prints `FIXED <class>` (still a
pass) when a gap closes; then drop it from `GAPS` in the test and from below.

## Covered by `redact-board-log.sh`

IPv4, IPv6, MAC, `user@host` (host part), and `serial number <value>` in free
text.

## Expected gaps (a later item should fix them)

| class | what leaks | example line shape |
|---|---|---|
| host | host name in the journal prefix, `Dec 19 10:00:01 <host> weston[pid]:`; bare host names in free text or device names | every journal line |
| user | user name in free text (`opened session for user <name>`, `ssh session for <name> from ...`) and the login part of `user@host` | session and remote-peer lines |
| serial | `Serial Number: <v>` when it follows a journal prefix (the rule is anchored at line start); EDID `serial '<v>'` | head/EDID lines |

Not a gap, kept on purpose: `/run/user/<uid>/wayland-N` carries a numeric uid,
not a name, and `check-no-farm-ids.sh` does not flag it.

Not exercised: seat names beyond `seat0`, `.local`/dotted host names (a login
at a dotted domain is flagged by the scan), IPv4-in-IPv6, zone ids.
