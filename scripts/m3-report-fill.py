#!/usr/bin/env python3
"""Fill docs/m3-am62p-report-template.md from the files of an AM62P session.

Usage:
  m3-report-fill.py --date YYYY-MM-DD [--console FILE] [--board-info FILE]
                    [--torizon-check FILE] [--photos DIR] [--verdicts DIR]
                    [--photo-link-base PATH] [--text KEY=VALUE ...]
                    > report.md

Writes the filled report to stdout. A placeholder whose value is not in the
inputs stays as '<...>' and is listed on stderr; nothing is invented.
Exit: 0 everything filled, 1 placeholders remain, 2 input error.
See m3-report-fill-README.md. Standard library only.
"""
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
TEMPLATE = os.path.join(HERE, "..", "docs", "m3-am62p-report-template.md")
TEXT_KEYS = ("image", "route", "build-inputs", "composition", "fixes",
             "stopped", "restored", "rebooted")

SECRET_RES = [
    re.compile(r"(?<![0-9.])(?:[0-9]{1,3}\.){3}[0-9]{1,3}(?![0-9])"),
    re.compile(r"(?<![0-9A-Za-z:])(?:[0-9A-Fa-f]{1,4}:){3,7}[0-9A-Fa-f]{1,4}(?![0-9A-Za-z:])"),
    re.compile(r"(?<![0-9A-Za-z:])(?:[0-9A-Fa-f]{1,4}:){1,6}:[0-9A-Fa-f]{1,4}"),
    re.compile(r"(?<![0-9A-Fa-f:-])(?:(?:[0-9A-Fa-f]{2}:){5}|(?:[0-9A-Fa-f]{2}-){5})[0-9A-Fa-f]{2}(?![0-9A-Fa-f:-])"),
    re.compile(r"/dev/(?:tty[A-Za-z0-9_]+|serial/by-id)\S*"),
    re.compile(r"[A-Za-z0-9_][A-Za-z0-9._-]*@(?!example\.|github\.com)[A-Za-z][A-Za-z0-9-]*"),
]

warnings = []


class InputError(Exception):
    pass


def clean(s):
    """One line, no angle brackets, board secrets redacted."""
    s = s.replace("\0", "").replace("<redacted>", "[redacted]")
    s = re.sub(r"\s+", " ", s).strip().replace("<", "(").replace(">", ")")
    for r in SECRET_RES:
        if r.search(s):
            warnings.append("redacted a board-secret pattern in an input value")
            s = r.sub("[redacted]", s)
    return s


def read_text(path, what):
    try:
        with open(path, "rb") as f:
            data = f.read()
    except OSError as e:
        raise InputError("cannot read %s %s: %s" % (what, path, e.strerror))
    return data.replace(b"\0", b"").decode("utf-8", "replace").replace("\r", "")


def parse_console(path):
    scenes, result = {}, None
    pre = re.compile(r"^\s*(?:\[[^\]]*\]\s*)?")
    for raw in read_text(path, "console").split("\n"):
        line = raw[pre.match(raw).end():].rstrip()
        m = re.match(r"SCENE ([1-8])(?!\d)", line)
        if m:
            scenes[int(m.group(1))] = line
        elif re.match(r"RESULT (PASS|FAIL)\b", line):
            result = line
    return scenes, result


def scene_facts(line):
    def num(rx):
        m = re.search(rx, line)
        return int(m.group(1)) if m else None
    name = re.match(r"SCENE \d+ ([^\s:]+)", line)
    return {
        "name": name.group(1) if name else None,
        "commits": num(r"\bcommits[ =](\d+)"),
        "latched": num(r"\blatched[ =](\d+)"),
        "released": num(r"\breleased[ =](\d+)"),
        "released_exp": num(r"\breleased \d+ \(expected (\d+)\)"),
        "status": num(r"\bstatus (-?\d+)"),
        "status_exp": num(r"\bstatus -?\d+ \(expected (-?\d+)\)"),
        "refused": num(r"\brefused[ =](\d+)"),
    }


def parse_board_info(path):
    d = {}
    for line in read_text(path, "board-info").split("\n"):
        m = re.match(r"\|\s*(.*?)\s*\|\s*(.*?)\s*\|\s*$", line)
        if m and m.group(1) != "Item" and not set(m.group(1)) <= {"-", " "}:
            d[m.group(1)] = m.group(2)
    if not d:
        raise InputError("board-info %s has no '| item | value |' rows" % path)
    return d


def parse_torizon(path):
    d, verdict = {}, None
    for line in read_text(path, "torizon-check").split("\n"):
        if line.startswith("TORIZON "):
            verdict = line.strip()
        else:
            k, _, v = line.partition(" ")
            if k.isupper():
                d.setdefault(k, v.strip())
    return d, verdict


def find_scene_file(dirpath, n, exts, what):
    try:
        names = sorted(os.listdir(dirpath))
    except OSError as e:
        raise InputError("cannot list %s %s: %s" % (what, dirpath, e.strerror))
    rx = re.compile(r"^(?:photo[-_]?)?scene[-_]?0*%d(?![0-9])" % n, re.I)
    for nm in names:
        if rx.match(nm) and nm.lower().rsplit(".", 1)[-1] in exts:
            return nm
    return None


def _detail(total, bad):
    if not total:
        return "(no per-region lines)"
    s = "%d of %d checks pass" % (total - len(bad), total)
    if bad:
        s += "; failed: " + ", ".join(bad[:5])
    return s


def parse_verdict(path):
    txt = read_text(path, "verdict")
    stripped = txt.strip()
    if stripped.startswith("{"):
        try:
            j = json.loads(stripped)
        except ValueError:
            return None
        if isinstance(j, dict) and isinstance(j.get("pass"), bool):
            rows = [r for k in ("regions", "regions_after", "compare")
                    for r in j.get(k, []) if isinstance(r, dict)]
            bad = [clean(str(r.get("name"))) for r in rows if not r.get("ok")]
            return ("PASS" if j["pass"] else "FAIL"), _detail(len(rows), bad)
        return None
    lines = [l.strip() for l in txt.split("\n") if l.strip()]
    for l in reversed(lines):
        m = re.match(r"VERDICT:\s*(PASS|FAIL)\b", l)
        if m:
            rows = [x for x in lines if re.match(r"(PASS|FAIL)\s", x)]
            bad = [clean(x.split()[1]) if len(x.split()) > 1 else "?"
                   for x in rows if x.startswith("FAIL")]
            return m.group(1), _detail(len(rows), bad)
    for l in lines:
        m = re.match(r"(SKIP|BLOCKED)\b[:\s]*(.*)", l)
        if m:
            return m.group(1), clean(m.group(2)) or "(no reason given)"
    return None


def sub_line(text, pattern, value):
    """Replace the first match of a regex (group 1 is kept) with value."""
    new, n = re.subn(pattern, lambda m: m.group(1) + value, text, count=1)
    return new if n else text


def parse_args(argv):
    opts = {"text": {}}
    flags = ("--console", "--board-info", "--torizon-check", "--photos",
             "--verdicts", "--date", "--photo-link-base", "--text")
    i = 0
    while i < len(argv):
        a = argv[i]
        if a in ("-h", "--help"):
            print(__doc__)
            sys.exit(0)
        if a not in flags or i + 1 >= len(argv):
            raise InputError("bad or incomplete argument: %s" % a)
        v = argv[i + 1]
        if a == "--text":
            k, eq, val = v.partition("=")
            if not eq or k not in TEXT_KEYS:
                raise InputError("--text KEY=VALUE, KEY one of: " + ", ".join(TEXT_KEYS))
            opts["text"][k] = clean(val)
        else:
            opts[a[2:]] = v
        i += 2
    date = opts.get("date")
    if not date or not re.match(r"^\d{4}-\d{2}-\d{2}$", date):
        raise InputError("--date YYYY-MM-DD is required")
    return opts


def fill_board(out, opts):
    bi = parse_board_info(opts["board-info"])
    if bi.get("device-tree model"):
        out = sub_line(out, r"(Board: )<[^>\n]*>", clean(bi["device-tree model"]))
    bsp = bi.get("os-release PRETTY_NAME") or " ".join(
        x for x in (bi.get("os-release NAME"), bi.get("os-release VERSION_ID")) if x)
    if bsp:
        if bi.get("os-release BUILD_ID"):
            bsp += ", build " + bi["os-release BUILD_ID"]
        out = sub_line(out, r"(BSP: )<[^>\n]*>", clean(bsp))
    if bi.get("kernel release (uname -r)"):
        k = clean(bi["kernel release (uname -r)"])
        kv = bi.get("kernel version (uname -v)")
        out = sub_line(out, r"(Kernel: )<[^>\n]*>", k + (" (%s)" % clean(kv) if kv else ""))
    for key, val in bi.items():
        if key.startswith("drm ") and "status: connected" in val:
            mode = re.search(r"modes:\s*(\S+)", val)
            edid = re.search(r"edid name:\s*([^;]*)", val)
            en = edid.group(1).strip() if edid else "none"
            p = ("%s, " % en) if en and en != "none" else "panel name not in EDID, "
            p += ("mode %s (refresh rate not in the input)" % mode.group(1)
                  if mode and mode.group(1) != "none" else "mode not in the input")
            p += ", output connector %s" % key[4:]
            out = sub_line(out, r"(Panel: )<[^>\n]*>", clean(p))
            break
    return out


def fill_console(out, opts):
    scenes, result = parse_console(opts["console"])
    for n in range(1, 9):
        if n in scenes:
            out = sub_line(out, r"(```\n(?:.*\n)*?)\[trace\] SCENE %d <name>[^\n]*\n" % n,
                           scenes[n] + "\n")
        else:
            warnings.append("console has no SCENE %d line" % n)
    if result:
        out = sub_line(out, r"(```\n(?:.*\n)*?)\[trace\] RESULT <PASS\|FAIL>\n", result + "\n")
    else:
        warnings.append("console has no RESULT line")
    facts = {n: scene_facts(l) for n, l in scenes.items()}
    diff = []
    for n in range(1, 9):
        f = facts.get(n)
        if f and f["commits"] is not None and f["latched"] is not None:
            same = f["commits"] == f["latched"]
            if not same:
                diff.append(n)
            out = sub_line(out, r"(\| %d \| )<n> \| <n> \| <yes/no> \|" % n,
                           "%d | %d | %s |" % (f["commits"], f["latched"], "yes" if same else "no"))
    if all(n in facts and facts[n]["commits"] is not None and facts[n]["latched"] is not None
           for n in range(1, 9)):
        msg = ("Latched equals commits in every scene." if not diff else
               "Latched differs from commits in scene(s) %s; see the console lines above."
               % ", ".join(map(str, diff)))
        out = sub_line(out, r"(\n)<explanation of any difference[^>]*>", msg)

    rel = []
    for n in range(1, 9):
        f = facts.get(n)
        if not f:
            continue
        if f["released"] is not None:
            e = " (expected %d)" % f["released_exp"] if f["released_exp"] is not None else ""
            rel.append("- Scene %d: released %d%s" % (n, f["released"], e))
        elif f["refused"] or f["status"] not in (None, 0):
            rel.append("- Scene %d: refused, nothing presented, nothing released" % n)
    if len(rel) == 8:
        out = sub_line(out, r"(\n)<per scene: planes released[^>]*>",
                       "\n".join(rel) + "\n\nThe console does not report a leaked plane; "
                       "this report makes no claim about one.")

    ref, known = [], 0
    for n in range(1, 9):
        f = facts.get(n)
        if not f:
            continue
        if f["status"] is not None or f["refused"] is not None:
            known += 1
        if f["refused"] or f["status"] not in (None, 0):
            e = ""
            if f["status_exp"] is not None:
                e = ", expected" if f["status_exp"] == f["status"] else \
                    ", NOT the expected status %d" % f["status_exp"]
            ref.append("- Scene %d (%s): status %s%s" % (
                n, f["name"] or "?", f["status"] if f["status"] is not None else "refused", e))
    if len(facts) == 8 and known == 8:
        out = sub_line(out, r"(\n)<which scenes were refused[^>]*>",
                       "\n".join(ref) if ref else "No scene was refused.")
    return out


def fill_scene_files(out, opts):
    base = opts.get("photo-link-base")
    for n in range(1, 9):
        if "photos" in opts:
            nm = find_scene_file(opts["photos"], n, ("png", "jpg", "jpeg"), "photos")
            if nm:
                b = base if base is not None else opts["photos"]
                link = (b.rstrip("/") + "/" if b else "") + nm
                out = sub_line(out, r"(- Photo %d: )<[^>\n]*>" % n,
                               "[%s](%s)" % (clean(nm), clean(link)))
            else:
                warnings.append("no photograph for scene %d in %s" % (n, opts["photos"]))
        if "verdicts" in opts:
            nm = find_scene_file(opts["verdicts"], n,
                                 ("txt", "json", "log", "out", "md"), "verdicts")
            v = parse_verdict(os.path.join(opts["verdicts"], nm)) if nm else None
            if v:
                out = sub_line(out, r"(- Scene %d: camera-check )<PASS\|FAIL\|SKIP\|BLOCKED> <detail>" % n,
                               "%s %s" % v)
            else:
                warnings.append("no usable camera-check verdict for scene %d in %s"
                                % (n, opts["verdicts"]))
    return out


def fill_restore(out, opts):
    tz, verdict = parse_torizon(opts["torizon-check"])
    m = re.match(r"(\d{4}-\d{2}-\d{2})", tz.get("DATE", ""))
    if m:
        out = sub_line(out, r"(Date: )<YYYY-MM-DD of the restore>", m.group(1))
    txt = None
    if verdict and verdict.startswith("TORIZON UP"):
        osn = tz.get("OS_PRETTY_NAME") or tz.get("OS_NAME") or "os-release name not reported"
        txt = "yes, %s; os-release %s, kernel %s, systemd %s" % (
            verdict, osn, tz.get("KERNEL", "not reported"), tz.get("SYSTEMD", "not reported"))
    elif verdict:
        txt = "NO, " + verdict
        warnings.append("torizon-check did not report TORIZON UP: " + verdict)
    if txt:
        out = sub_line(out, r"(- Torizon up over ssh: )<[^>]*>", clean(txt))
    return out


TEXT_PATS = {
    "image": r"(- Image: )<[^>\n]*>", "route": r"(- Route: )<[^>\n]*>",
    "build-inputs": r"(- Build inputs: )<[^>\n]*>",
    "composition": r"(## Two-plane composition\n\n)<[^>]*>",
    "fixes": r"(## Fixes and repeat runs\n\n)<[^>]*>",
    "stopped": r"(- Stopped or unbound before the run: )<[^>]*>",
    "restored": r"(- Restored: )<[^>]*>",
    "rebooted": r"(- Rebooted into the Torizon boot chain: )<[^>]*>",
}


def main(argv):
    opts = parse_args(argv)
    out = read_text(TEMPLATE, "template")
    if "## Date" not in out:
        raise InputError("template has no '## Date' heading")

    # the preamble and the "Filled by" notes are template instructions
    out = "# M3 AM62P board report\n\n" + out[out.index("## Date"):]
    out = re.sub(r"\nFilled by:.*?(?:\n\n|\Z)", "\n", out, flags=re.S)
    out = out.replace("\nReplace each placeholder path with the committed photograph "
                      "(the checker\nverifies that linked files exist).\n", "")
    out = re.sub(r"\n{3,}", "\n\n", out)

    out = sub_line(out, r"(Date: )<YYYY-MM-DD of the board run>", opts["date"])
    if "board-info" in opts:
        out = fill_board(out, opts)
    if "console" in opts:
        out = fill_console(out, opts)
    out = fill_scene_files(out, opts)
    if "torizon-check" in opts:
        out = fill_restore(out, opts)
    for k, v in opts["text"].items():
        out = sub_line(out, TEXT_PATS[k], v)

    left = []
    for m in re.finditer(r"<[^<>]+>", out):
        ln = out.count("\n", 0, m.start()) + 1
        left.append("line %d: %s" % (ln, re.sub(r"\s+", " ", m.group(0))))
    sys.stdout.write(out)
    for w in dict.fromkeys(warnings):
        print("m3-report-fill: note: " + w, file=sys.stderr)
    for l in left:
        print("m3-report-fill: unfilled " + l, file=sys.stderr)
    return 1 if left else 0


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv[1:]))
    except InputError as e:
        print("m3-report-fill: error: %s" % e, file=sys.stderr)
        sys.exit(2)
