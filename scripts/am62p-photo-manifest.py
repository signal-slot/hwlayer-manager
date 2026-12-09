#!/usr/bin/env python3
"""am62p-photo-manifest: per-scene photograph lines for the M3 AM62P report.

  am62p-photo-manifest.py --photos DIR --verdicts DIR [--link-prefix PREFIX]
                          [--require-pass] [--scenes A-B | N,M,...]

DIR (photos) holds sceneN.jpg, sceneN.jpeg or sceneN.png for N = 1..8.
DIR (verdicts) holds sceneN.txt (the saved stdout of scripts/camera-check.py;
its last "VERDICT: PASS|FAIL" line counts) or sceneN.json (the saved
camera-check.py --json output; its "pass" field counts).
PREFIX is the relative path from the report to the photo directory; default
is the --photos value if that is relative. Absolute prefixes are refused so
that no host path reaches the report.

--scenes (default 1-8, old behaviour and output) selects other scenes, e.g.
9-12 for M3-03. With --scenes a scene may have several HOLD states: files
sceneN-<hold>.jpg|jpeg|png with a matching sceneN-<hold>.txt|json (<hold> is
the name given to hold() in the scene source); plain sceneN.* also counts as
one HOLD. Every photograph needs its verdict. Hold lines read
  - Scene N (hold NAME): camera-check PASS - [file](link) sha256 HEX

Prints a markdown section on stdout, one line per scene, in the form that
scripts/check-m3-report.sh accepts:
  - Scene N: camera-check PASS - [sceneN.jpg](PREFIX/sceneN.jpg) sha256 HEX
Never reads picture metadata, copies files, or runs the camera.
Exit: 0 ok, 1 a photo or verdict is missing/ambiguous (nothing on stdout)
or, with --require-pass, a verdict is FAIL, 2 usage error.
"""
import hashlib
import json
import os
import re
import sys

SCENES = range(1, 9)
EXTS = (".jpg", ".jpeg", ".png")
VERDICT_RE = re.compile(r"^VERDICT:\s*(PASS|FAIL)\s*$")


def parse_scenes(spec):
    out = []
    for part in spec.split(","):
        m = re.match(r"^(\d+)(?:-(\d+))?$", part)
        if not m:
            raise ValueError("bad --scenes: " + spec)
        a = int(m.group(1))
        b = int(m.group(2) or a)
        if a < 1 or b < a:
            raise ValueError("bad --scenes: " + spec)
        out.extend(x for x in range(a, b + 1) if x not in out)
    return out


def find_holds(d, n):
    """[(stem, hold-or-None, photo file)] for scene n, plain scene first."""
    pat = re.compile(r"^(scene%d(?:-([A-Za-z0-9_][A-Za-z0-9_-]*))?)(\.jpg|\.jpeg|\.png)$" % n)
    by = {}
    for f in sorted(os.listdir(d)):
        m = pat.match(f)
        if m and os.path.isfile(os.path.join(d, f)):
            by.setdefault(m.group(1), (m.group(2), []))[1].append(f)
    res = []
    for stem in sorted(by, key=lambda k: (by[k][0] is not None, k)):
        hold, files = by[stem]
        if len(files) > 1:
            raise ValueError("scene %d: more than one photograph of %s: %s"
                             % (n, stem, ", ".join(files)))
        res.append((stem, hold, files[0]))
    if not res:
        raise ValueError("scene %d: no photograph (scene%d[-HOLD].jpg|jpeg|png)" % (n, n))
    return res


def find_photo(d, n):
    hits = [f for f in (("scene%d" % n) + e for e in EXTS)
            if os.path.isfile(os.path.join(d, f))]
    if not hits:
        raise ValueError("scene %d: no photograph (scene%d.jpg|jpeg|png)" % (n, n))
    if len(hits) > 1:
        raise ValueError("scene %d: more than one photograph: %s" % (n, ", ".join(hits)))
    return hits[0]


def read_verdict(d, n, stem=None):
    stem = stem or "scene%d" % n
    txt = os.path.join(d, stem + ".txt")
    js = os.path.join(d, stem + ".json")
    have = [p for p in (txt, js) if os.path.isfile(p)]
    if not have:
        raise ValueError("scene %d: no camera-check output (%s.txt|json)" % (n, stem))
    if len(have) > 1:
        raise ValueError("scene %d: both %s.txt and .json present" % (n, stem))
    p = have[0]
    try:
        with open(p, encoding="utf-8", errors="replace") as f:
            text = f.read()
    except OSError as e:
        raise ValueError("scene %d: cannot read %s: %s" % (n, os.path.basename(p), e.strerror))
    if p == js:
        try:
            v = json.loads(text)["pass"]
        except (ValueError, KeyError, TypeError):
            raise ValueError("scene %d: %s.json has no \"pass\" field" % (n, stem))
        if not isinstance(v, bool):
            raise ValueError("scene %d: \"pass\" is not true/false" % n)
        return "PASS" if v else "FAIL"
    last = None
    for line in text.splitlines():
        m = VERDICT_RE.match(line.strip())
        if m:
            last = m.group(1)
    if last is None:
        raise ValueError("scene %d: no 'VERDICT: PASS|FAIL' line in %s.txt" % (n, stem))
    return last


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for blk in iter(lambda: f.read(65536), b""):
            h.update(blk)
    return h.hexdigest()


def main(argv):
    photos = verdicts = prefix = scenes = None
    req = False
    it = iter(argv[1:])
    try:
        for a in it:
            if a == "--photos":
                photos = next(it)
            elif a == "--verdicts":
                verdicts = next(it)
            elif a == "--link-prefix":
                prefix = next(it)
            elif a == "--scenes":
                scenes = next(it)
            elif a == "--require-pass":
                req = True
            elif a in ("-h", "--help"):
                print(__doc__)
                return 0
            else:
                raise StopIteration
    except StopIteration:
        pass
    else:
        if photos and verdicts:
            if prefix is None:
                prefix = photos
            if os.path.isabs(prefix) or re.match(r"^[A-Za-z][A-Za-z0-9+.-]*:", prefix):
                print("error: link prefix must be a relative path", file=sys.stderr)
                return 2
            prefix = prefix.rstrip("/")
            lines, errors = [], []
            sel = None
            if scenes is not None:
                try:
                    sel = parse_scenes(scenes)
                except ValueError as e:
                    print("error: %s" % e, file=sys.stderr)
                    return 2
            for n in (sel or SCENES):
                if sel:
                    try:
                        holds = find_holds(photos, n)
                    except (ValueError, OSError) as e:
                        errors.append(str(e))
                        continue
                    for stem, hold, f in holds:
                        try:
                            v = read_verdict(verdicts, n, stem)
                            digest = sha256(os.path.join(photos, f))
                        except (ValueError, OSError) as e:
                            errors.append(str(e))
                            continue
                        if req and v != "PASS":
                            errors.append("scene %d: camera-check verdict of %s is %s"
                                          % (n, stem, v))
                        link = "%s/%s" % (prefix, f) if prefix else f
                        lab = "Scene %d" % n + (" (hold %s)" % hold if hold else "")
                        lines.append("- %s: camera-check %s - [%s](%s) sha256 %s"
                                     % (lab, v, f, link, digest))
                    continue
                try:
                    f = find_photo(photos, n)
                    v = read_verdict(verdicts, n)
                    digest = sha256(os.path.join(photos, f))
                except (ValueError, OSError) as e:
                    errors.append(str(e))
                    continue
                if req and v != "PASS":
                    errors.append("scene %d: camera-check verdict is %s" % (n, v))
                link = "%s/%s" % (prefix, f) if prefix else f
                lines.append("- Scene %d: camera-check %s - [%s](%s) sha256 %s"
                             % (n, v, f, link, digest))
            if errors:
                for e in errors:
                    print("am62p-photo-manifest: " + e, file=sys.stderr)
                return 1
            print("## Photographs and camera-check\n")
            print("\n".join(lines))
            return 0
    print("usage: am62p-photo-manifest.py --photos DIR --verdicts DIR "
          "[--link-prefix PREFIX] [--require-pass] [--scenes SPEC]", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
