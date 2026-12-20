#!/usr/bin/env python3
"""Does a DRM coexistence run depend on the kernel's DRM permission bypass?

    python3 -I scripts/lease-bypass-judge.py [--role COMMAND=ROLE]... [FILE|-]...

Reads one or more debugfs `clients` snapshots (the raw `cat
/sys/kernel/debug/dri/0/clients` text, a `=== clients` section of a
drm-lease-state-snapshot dump, or a `--- clients` section of a session log)
and prints one stable line per snapshot plus one overall line:

    SNAPSHOT name=<f>#<i> section=<t> clients=<n> labelled=<n> master-y=<n> master-n=<n> verdict=<V> reason=<slug> detail=<list>
    BYPASS <V> reason=<slug> detail=<list> snapshots=<n> needed=<n> unknown=<n> not-needed=<n> labels-unused=<list>

V is NOT-NEEDED, NEEDED or UNKNOWN. Exit 0 NOT-NEEDED, 1 NEEDED, 3 UNKNOWN,
2 usage. With no FILE argument, or with `-`, the snapshots come from stdin.
Empty fields print as `-`.

`--role COMMAND=ROLE` says what each process on the card is meant to be:
lessor (the process that creates the leases), lessee (a process holding a
lease fd), master (the process meant to own the card and modeset it) and
other (anything else; it never decides the verdict). Repeat `--role`. The
`command` column holds a `comm` cut to 15 characters, so a longer label also
matches the row it was cut from (`drm-lease-manager` and the row
`drm-lease-manag`).

The verdict is **inferred** from the snapshot plus upstream DRM semantics
(read from source; see scripts/lease-bypass-judge-README.md). It is not a
test of the kernel: a snapshot shows one instant and cannot say who drew a
frame.
"""

import argparse
import os
import re
import sys

ROLES = ("lessor", "lessee", "master", "other")

# Upstream, a client may only run the ioctls its role needs while it is the
# current master (drm_ioctl_permit, drivers/gpu/drm/drm_ioctl.c). The reason
# slug names the role of the client that is not master, so a reader can tell
# which upstream check the kernel must have let through.
REASON_FOR_ROLE = {
    "lessor": "lessor-not-master",
    "lessee": "lessee-not-master",
    "master": "modeset-client-not-master",
}

REASON_ALL_MASTER = "all-labelled-clients-master"
REASON_NO_CLIENTS = "no-clients"
REASON_NO_LABELS = "no-role-labels"
REASON_NO_TABLES = "no-clients-tables"

SEVERITY = {"NOT-NEEDED": 0, "UNKNOWN": 1, "NEEDED": 2}
EXIT_CODE = {"NOT-NEEDED": 0, "NEEDED": 1, "UNKNOWN": 3}

# A section marker, as in `--- clients` (session logs) or `=== clients`
# (drm-lease-state-snapshot.sh dumps). Only used to name the snapshot.
DELIM_RE = re.compile(r"^([=-]{2,})\s*(.*?)\s*$")

# The debugfs clients header always starts with `command`. A line such as
# `CLIENT dri=0   command  tgid dev master ...` (the holders section of a
# state dump) is not a clients snapshot, so its first token is not `command`
# and it is skipped.
HEADER_TOKENS = ("command", "tgid", "master")

COMM_LEN = 15  # a `comm` is TASK_COMM_LEN - 1 characters


class Snapshot(object):
    """One debugfs `clients` table."""

    def __init__(self, name, section):
        self.name = name
        self.section = section
        self.rows = []


def header_columns(line):
    """Column name to index for a clients header line, or None."""
    tokens = line.split()
    if not tokens or tokens[0] != HEADER_TOKENS[0]:
        return None
    for want in HEADER_TOKENS:
        if want not in tokens:
            return None
    return dict((token, index) for index, token in enumerate(tokens))


def row_fields(line, columns):
    """The fields of a clients row, or None if the line is not one."""
    tokens = line.split()
    if len(tokens) != len(columns):
        return None
    try:
        int(tokens[columns["tgid"]])
    except ValueError:
        return None
    if tokens[columns["master"]] not in ("y", "n"):
        return None
    return tokens


def field(tokens, columns, name):
    """An optional column of a row, or '?' when the kernel did not print it."""
    index = columns.get(name)
    return tokens[index] if index is not None else "?"


def parse_snapshots(text, base):
    """Every clients table in `text`, in the order printed."""
    snapshots = []
    lines = text.splitlines()
    delim_line = -10
    delim_title = ""
    index = 0
    pos = 0
    while pos < len(lines):
        delim = DELIM_RE.match(lines[pos])
        if delim:
            delim_line = pos
            delim_title = delim.group(2)
            pos += 1
            continue
        columns = header_columns(lines[pos])
        if columns is None:
            pos += 1
            continue
        index += 1
        snap = Snapshot("%s#%d" % (base, index), "clients")
        # A marker immediately above the header names the section.
        if 0 <= pos - delim_line <= 2 and delim_title:
            snap.section = delim_title
        pos += 1
        while pos < len(lines):
            tokens = row_fields(lines[pos], columns)
            if tokens is None:
                break
            snap.rows.append(
                {
                    "command": tokens[columns["command"]],
                    "tgid": tokens[columns["tgid"]],
                    "dev": field(tokens, columns, "dev"),
                    "master": tokens[columns["master"]],
                    "authenticated": field(tokens, columns, "a"),
                    "uid": field(tokens, columns, "uid"),
                    "role": None,
                }
            )
            pos += 1
        snapshots.append(snap)
    return snapshots


def parse_role(arg):
    """`COMMAND=ROLE` to a pair, or a ValueError."""
    if "=" not in arg:
        raise ValueError("--role wants COMMAND=ROLE, got %r" % (arg,))
    command, _, role = arg.partition("=")
    command = command.strip()
    role = role.strip()
    if not command:
        raise ValueError("--role has no COMMAND in %r" % (arg,))
    if role not in ROLES:
        raise ValueError("--role %r: ROLE must be one of %s" % (arg, "|".join(ROLES)))
    return command, role


def label_for(command, labels):
    """The label a role was given for `command`, or None.

    The `command` column is a `comm` cut to 15 characters, so a longer label
    also matches the row it was cut from.
    """
    if command in labels:
        return command
    if len(command) >= COMM_LEN:
        best = None
        for label in labels:
            if label.startswith(command) and (best is None or len(label) > len(best)):
                best = label
        if best is not None:
            return best
    return None


def judge(snap, labels):
    """(verdict, reason, detail, matched_labels) for one snapshot."""
    if not snap.rows:
        return "UNKNOWN", REASON_NO_CLIENTS, "", set()
    matched = set()
    offenders = []
    for row in snap.rows:
        label = label_for(row["command"], labels)
        if label is None:
            row["role"] = None
            continue
        matched.add(label)
        row["role"] = labels[label]
        if row["master"] == "n":
            offenders.append(row)
    if not matched:
        return "UNKNOWN", REASON_NO_LABELS, "", matched
    if offenders:
        first = offenders[0]
        detail = ",".join("%s(%s)" % (row["command"], row["tgid"]) for row in offenders)
        return "NEEDED", REASON_FOR_ROLE[first["role"]], detail, matched
    return "NOT-NEEDED", REASON_ALL_MASTER, "", matched


def fmt(value):
    """A field value, or '-' when there is none."""
    return value if value else "-"


def fmt_list(values):
    """A comma-separated field, or '-' when the list is empty."""
    return ",".join(values) if values else "-"


def read_inputs(paths):
    """[(text, base name)] for the files and stdin named by `paths`."""
    texts = []
    if not paths or paths == ["-"]:
        return [(sys.stdin.read(), "stdin")]
    for path in paths:
        if path == "-":
            texts.append((sys.stdin.read(), "stdin"))
            continue
        try:
            with open(path, "r", encoding="utf-8", errors="replace") as handle:
                texts.append((handle.read(), os.path.basename(path)))
        except OSError as exc:
            sys.stderr.write("lease-bypass-judge: cannot read %s: %s\n" % (path, exc))
            raise SystemExit(2)
    return texts


def main(argv):
    parser = argparse.ArgumentParser(
        prog="lease-bypass-judge.py",
        description=(
            "Judge from debugfs `clients` snapshots whether a DRM coexistence "
            "run depends on a kernel DRM permission bypass. The verdict is "
            "inferred from the snapshot plus upstream semantics, not measured "
            "against the kernel."
        ),
    )
    parser.add_argument(
        "files",
        nargs="*",
        metavar="FILE",
        help="a file with one or more clients snapshots, or - for stdin",
    )
    parser.add_argument(
        "--role",
        dest="role_args",
        action="append",
        default=[],
        metavar="COMMAND=ROLE",
        help="label a command as %s (repeatable)" % "|".join(ROLES),
    )
    args = parser.parse_args(argv)

    labels = {}
    for arg in args.role_args:
        try:
            command, role = parse_role(arg)
        except ValueError as exc:
            sys.stderr.write("lease-bypass-judge: %s\n" % (exc,))
            return 2
        labels[command] = role

    texts = read_inputs(args.files)
    if not "".join(text for text, _ in texts).strip():
        sys.stderr.write("lease-bypass-judge: no input\n")
        return 2

    snapshots = []
    for text, base in texts:
        snapshots.extend(parse_snapshots(text, base))

    if not snapshots:
        print(
            "BYPASS UNKNOWN reason=%s detail=- snapshots=0 needed=0 unknown=0 "
            "not-needed=0 labels-unused=%s"
            % (REASON_NO_TABLES, fmt_list(sorted(labels)))
        )
        return EXIT_CODE["UNKNOWN"]

    results = []
    matched = set()
    for snap in snapshots:
        verdict, reason, detail, used = judge(snap, labels)
        matched |= used
        results.append((snap, verdict, reason, detail))
        print(
            "SNAPSHOT name=%s section=%s clients=%d labelled=%d master-y=%d "
            "master-n=%d verdict=%s reason=%s detail=%s"
            % (
                snap.name,
                snap.section,
                len(snap.rows),
                len([row for row in snap.rows if row["role"]]),
                len([row for row in snap.rows if row["master"] == "y"]),
                len([row for row in snap.rows if row["master"] == "n"]),
                verdict,
                reason,
                fmt(detail),
            )
        )

    worst = max(results, key=lambda item: SEVERITY[item[1]])[1]
    reason = ""
    detail = ""
    for _, verdict, snap_reason, snap_detail in results:
        if verdict == worst:
            reason, detail = snap_reason, snap_detail
            break

    counts = dict((name, 0) for name in SEVERITY)
    for _, verdict, _, _ in results:
        counts[verdict] += 1

    print(
        "BYPASS %s reason=%s detail=%s snapshots=%d needed=%d unknown=%d "
        "not-needed=%d labels-unused=%s"
        % (
            worst,
            reason,
            fmt(detail),
            len(results),
            counts["NEEDED"],
            counts["UNKNOWN"],
            counts["NOT-NEEDED"],
            fmt_list(sorted(set(labels) - matched)),
        )
    )
    return EXIT_CODE[worst]


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))