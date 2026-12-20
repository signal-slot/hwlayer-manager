#!/usr/bin/env python3
"""coexistence-summary: verdict lines for a two-client DRM coexistence run (WP5-07).

  coexistence-summary.py --case NAME --client LABEL=FILE [--client LABEL=FILE]
                         [--dlm FILE] [--case NAME2 ...]

Each --case opens a case; the --client and --dlm options after it belong to it.
Per case one line is printed:

  CASE <name> <label>=<access>(commits ok=N fail=N errors=...) ... dlm=<state> RESULT <verdict>

access: lease (harness got a drm-lease-manager lease), master (harness or
compositor drove an output as DRM master), none. errors: EBUSY, EACCES, EPERM,
LEASE (`Could not get DRM lease`; alone it gives INCOMPLETE) or MASTER (a master/compositor failure without errno), `-` if none. dlm:
refused | quiet | not-given. Commit counts are `n/a` when no record shows them.
The last line is `OVERALL <verdict>`. Verdicts:
  COEXIST-OK                 every case: all clients have master or lease, no error, no FAIL
  COEXIST-SECOND-MASTER-FAILED  some client was refused (errno / lease refused) in some case
  COEXIST-INCOMPLETE         anything else (fewer than two clients, no access evidence, a FAIL
                             without an access error)
Exit: 0 COEXIST-OK, 1 SECOND-MASTER-FAILED, 3 INCOMPLETE, 2 usage or input error.
Python 3 standard library only. See scripts/coexistence-summary-README.md.
"""
import re
import sys

ERRNOS = (
    ("EBUSY", re.compile(r"EBUSY|Device or resource busy|os error 16\b")),
    ("EACCES", re.compile(r"EACCES|Permission denied|os error 13\b")),
    ("EPERM", re.compile(r"EPERM|Operation not permitted|os error 1\b")),
)
MASTER_FAIL = re.compile(r"failed to (become|set|acquire)[^\n]*master|drmSetMaster failed|"
                         r"failed to create compositor", re.I)
WESTON_UP = re.compile(r"Output '[^']+' enabled")
# Read from Weston 15.0.2 + the AGL drm-lease patches (meta-agl 3cb893411904), not yet observed on the board:
# the patch logs nothing on success. Its name "imported DRM device fd" only appears in failure lines, and
# Weston 15 has no "using <device>" line. What a lessee Weston does log is "Command line: ... --drm-lease=NAME"
# (frontend/main.c). The old synthetic phrase "using imported DRM device fd" is kept for the earlier fixture.
# A failed lease logs "Could not get DRM lease <name>" (patch 0002, frontend/drm-lease.c).
WESTON_IMPORTED = re.compile(r"\busing imported DRM device fd\b|\bCommand line:.*\s--drm-lease(=|\s+)\S")
LEASE_FAILED = re.compile(r"Could not get DRM lease\b")
LEASE_REFUSED = re.compile(r"drmModeCreateLease failed|Can't fulfill lease request|lease refused", re.I)
KV = re.compile(r'(\w+)=("(?:[^"\\]|\\.)*"|\S*)')
VERDICT = re.compile(r"^VERDICT\s+(\S+)\s+(PASS|FAIL|BLOCKED)\b")


class UsageError(Exception):
    pass


def errnos(text):
    return [name for name, rx in ERRNOS if rx.search(text)]


def analyse_client(text):
    r = {"lease": False, "master": False, "ok": 0, "fail": 0, "counted": False,
         "errors": set(), "fails": 0, "passes": 0, "master_fail": False,
         "imported": False}
    for line in text.splitlines():
        if line.startswith("lease route="):
            r["lease"] = True
        elif line.startswith("output "):
            r["master"] = True
        elif WESTON_UP.search(line):
            r["master"] = True
        if WESTON_IMPORTED.search(line):
            r["imported"] = True
        if LEASE_FAILED.search(line):
            r["errors"].add("LEASE")
        m = VERDICT.match(line)
        if m:
            r["fails" if m.group(2) != "PASS" else "passes"] += 1
        if line.startswith(("commit ", "modeset ")):
            kv = dict(KV.findall(line))
            bad = kv.get("result", "ok") not in ("ok",) or "error" in kv
            r["counted"] = True
            r["fail" if bad else "ok"] += 1
        elif re.search(r"commit (failed|error)", line, re.I):
            r["counted"] = True
            r["fail"] += 1
        if re.search(r"error|failed|refused|FAIL|Error", line):
            r["errors"].update(errnos(line))
        if MASTER_FAIL.search(line):
            r["master_fail"] = True
    if r["master_fail"] and not r["errors"]:
        r["errors"].add("MASTER")
    # A Weston that imported the lease fd and enabled an output is a lessee, not a master.
    # One that failed to get the lease and fell back to the card is not.
    lessee = r["imported"] and r["master"] and "LEASE" not in r["errors"]
    access = "lease" if (r["lease"] or lessee) else "master" if r["master"] else "none"
    r["access"] = access
    return r


def analyse_dlm(text):
    if text is None:
        return {"state": "not-given", "errors": set()}
    errs, refused = set(), False
    for line in text.splitlines():
        if LEASE_REFUSED.search(line):
            refused = True
            errs.update(errnos(line))
    return {"state": "refused" if refused else "quiet", "errors": errs}


def case_verdict(clients, dlm):
    refused = dlm["state"] == "refused"
    denied = False
    for c in clients.values():
        if c["errors"] & {"EBUSY", "EACCES", "EPERM", "MASTER"}:
            denied = True
        # A late error after master access (compositor presenting) also counts.
    if refused:
        denied = True
    if denied:
        return "COEXIST-SECOND-MASTER-FAILED"
    if len(clients) < 2:
        return "COEXIST-INCOMPLETE"
    for c in clients.values():
        if "LEASE" in c["errors"]:  # lease not obtained: no coexistence was tested
            return "COEXIST-INCOMPLETE"
    for c in clients.values():
        if c["access"] == "none" or c["fails"]:
            return "COEXIST-INCOMPLETE"
    return "COEXIST-OK"


def fmt_client(label, c):
    commits = "ok=%d fail=%d" % (c["ok"], c["fail"]) if c["counted"] else "ok=n/a fail=n/a"
    errs = ",".join(sorted(c["errors"])) or "-"
    return "%s=%s(commits %s errors=%s)" % (label, c["access"], commits, errs)


def parse_args(argv):
    cases = []
    i = 0
    while i < len(argv):
        a = argv[i]
        if a in ("--case", "--client", "--dlm"):
            if i + 1 >= len(argv):
                raise UsageError("%s needs a value" % a)
            v = argv[i + 1]
            i += 2
            if a == "--case":
                if not re.fullmatch(r"[A-Za-z0-9_.-]+", v):
                    raise UsageError("bad case name: %s" % v)
                cases.append({"name": v, "clients": [], "dlm": None})
                continue
            if not cases:
                raise UsageError("%s before any --case" % a)
            if a == "--dlm":
                if cases[-1]["dlm"] is not None:
                    raise UsageError("two --dlm in case %s" % cases[-1]["name"])
                cases[-1]["dlm"] = v
            else:
                label, sep, path = v.partition("=")
                if not sep or not re.fullmatch(r"[A-Za-z0-9_.-]+", label) or not path:
                    raise UsageError("--client wants LABEL=FILE, got: %s" % v)
                if label in [l for l, _ in cases[-1]["clients"]]:
                    raise UsageError("duplicate client %s in case %s" % (label, cases[-1]["name"]))
                cases[-1]["clients"].append((label, path))
        else:
            raise UsageError("unknown argument: %s" % a)
    if not cases:
        raise UsageError("no --case given")
    return cases


def read(path):
    try:
        with open(path, encoding="utf-8", errors="replace") as f:
            return f.read()
    except OSError as e:
        raise UsageError("cannot read %s: %s" % (path, e.strerror))


def main(argv):
    try:
        cases = parse_args(argv)
        out, verdicts = [], []
        for case in cases:
            clients = {l: analyse_client(read(p)) for l, p in case["clients"]}
            dlm = analyse_dlm(read(case["dlm"]) if case["dlm"] else None)
            v = case_verdict(clients, dlm)
            verdicts.append(v)
            parts = [fmt_client(l, c) for l, c in clients.items()]
            dl = dlm["state"]
            if dlm["errors"]:
                dl += "(%s)" % ",".join(sorted(dlm["errors"]))
            out.append("CASE %s %s dlm=%s RESULT %s" % (case["name"], " ".join(parts), dl, v))
    except UsageError as e:
        print("error: %s" % e, file=sys.stderr)
        print(__doc__.split("\n\n")[0], file=sys.stderr)
        return 2
    if "COEXIST-SECOND-MASTER-FAILED" in verdicts:
        overall, rc = "COEXIST-SECOND-MASTER-FAILED", 1
    elif "COEXIST-INCOMPLETE" in verdicts:
        overall, rc = "COEXIST-INCOMPLETE", 3
    else:
        overall, rc = "COEXIST-OK", 0
    print("\n".join(out))
    print("OVERALL %s" % overall)
    return rc


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
