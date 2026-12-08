#!/bin/sh
# Check that source URLs in the i.MX95 / M2 Markdown docs are pinned.
# Usage: scripts/check-source-pins.sh [FILE.md ...]
# Default files (those that exist): docs/imx95-*.md, docs/m2-*.md,
# docs/imx95-zephyr/**/*.md. Run from anywhere; defaults are relative to the
# repository root. Needs python3 (stdlib only, run with -I). No network access.
#
# Checked URLs: hosts github.com, gitlab.com, git.toradex.com,
# source.codeaurora.org, anything with "codelinaro", and any URL containing
# /blob/, /tree/, /commit/ or ?h=. Fenced code blocks are scanned too.
#
# A URL is pinned (case 1) when the ref in its /blob/<ref>/, /tree/<ref>,
# /commit/<sha>, ?h= / ?id= or raw.githubusercontent.com position is a 7-40
# hex SHA or a tag-like ref (v1.2.3, lf-6.6.x_..., toradex_..., zephyr-v...,
# rel_...). It is also pinned (case 2) when the same line (a table row is one
# line) names such a SHA or tag outside any URL. Anything else is reported as
# "file:line: unpinned <url>": a moving branch (main, master, develop, HEAD,
# any other branch name) or a source-file URL (/blob/, /tree/, ?h=) with no
# ref at all.
#
# Version-tag refs are also pinned (case 3): a ?h= / ?id= value that, once
# URL-decoded, contains a dotted version number (09%2E01%2E00%2E008); a GitHub
# /releases/download/<tag>/ path whose tag has vN.N; and a /tree/ or /blob/
# ref containing vN.N(.N) or -vNN.NN.NN (openstlinux-...-v26.06.10). Refs such
# as master, main, scarthgap or any ref without a version number stay unpinned.
#
# Skipped: issue trackers and review links (/issues/, /pull/, /pulls/,
# /discussions/, /merge_requests/), docs sites (docs.zephyrproject.org,
# developer.toradex.com, nxp.com, ...), this repository's own links
# (github.com/signal-slot/hwlayer-manager), and bare repository home pages
# (host/org/repo with no file or ref part).
# Exit: 0 all pinned, 1 any unpinned, 2 usage error.

case ${1:-} in
    -*) echo "usage: $0 [FILE.md ...]" >&2; exit 2 ;;
esac

root=$(cd "$(dirname "$0")/.." && pwd) || exit 2
command -v python3 >/dev/null 2>&1 || { echo "$0: python3 not found" >&2; exit 2; }

exec python3 -I - "$root" "$@" <<'PY'
import glob, os, re, sys
from urllib.parse import urlsplit, parse_qs, unquote

root, files = sys.argv[1], sys.argv[2:]
if not files:
    pats = ["docs/imx95-*.md", "docs/m2-*.md", "docs/imx95-zephyr/**/*.md"]
    seen = []
    for p in pats:
        for f in sorted(glob.glob(os.path.join(root, p), recursive=True)):
            if os.path.isfile(f) and f not in seen:
                seen.append(f)
    files = seen
for f in files:
    if not os.path.isfile(f):
        print("check-source-pins: no such file: " + f, file=sys.stderr)
        sys.exit(2)

URL = re.compile(r"""https?://[^\s<>()\[\]"'`|]+""")
SHA = re.compile(r"(?<![0-9A-Za-z_])(?=[0-9a-f]*[0-9])(?=[0-9a-f]*[a-f])[0-9a-f]{7,40}(?![0-9A-Za-z_])")
TAG = re.compile(r"(?<![0-9A-Za-z_.-])(?:[vV]\d+\.\d+(?:\.\d+)*[\w.+-]*|lf-\d[\w.-]*|toradex_[\w.-]+|zephyr-v\d[\w.-]*|rel_[\w.-]+)")
SOURCE_HOSTS = ("github.com", "gitlab.com", "git.toradex.com", "source.codeaurora.org")
SKIP_PATH = ("/issues/", "/pull/", "/pulls/", "/discussions/", "/merge_requests/")
OWN = "github.com/signal-slot/hwlayer-manager"


def ref_ok(ref):
    return bool(re.fullmatch(r"[0-9a-fA-F]{7,40}", ref) or TAG.fullmatch(ref))


def version_ref(ref, kind):
    """Version-tag refs: kind 'query' (?h=/?id=) needs a dotted version after
    URL-decoding; 'path' (/tree/, /blob/, /releases/download/) needs vN.N or
    -vNN.NN.NN style."""
    ref = unquote(ref)
    if kind == "query":
        return bool(re.search(r"\d+\.\d+", ref))
    return bool(re.search(r"(?:^|[^0-9A-Za-z])[vV]\d+\.\d+", ref))


def classify(url):
    """Return 'skip', 'pinned' (case 1) or 'unpinned' (ref moving or absent)."""
    u = urlsplit(url)
    host, path = u.netloc.lower(), u.path
    marker = any(m in url for m in ("/blob/", "/tree/", "/commit/", "?h="))
    srchost = host in SOURCE_HOSTS or host.endswith(".github.com") \
        or "codelinaro" in host or "codelinaro" in path
    if not (srchost or marker):
        return "skip"
    if (host + path).startswith(OWN) or any(s in path + "/" for s in SKIP_PATH):
        return "skip"
    q = parse_qs(u.query)
    segs = [p for p in path.split("/") if p]
    ref = None
    m = re.search(r"/(?:blob|tree|commit)/([^/]+)", path)
    if host == "raw.githubusercontent.com":
        ref = segs[2] if len(segs) > 2 else None
    elif "id" in q or "h" in q:  # cgit: the ref is in the query, not the path
        ref = (q.get("id") or q.get("h"))[0]
    elif m:
        ref = m.group(1)
    else:
        t = re.search(r"/(?:releases/tag|releases/download|archive|tar\.gz|zip)/([^/]+)", path)
        if t:
            ref = re.sub(r"\.(tar\.gz|tar\.xz|zip)$", "", t.group(1))
        elif not marker and len(segs) <= 2 and not u.query:
            return "skip"  # repository home page
    if ref is not None and ref_ok(ref):
        return "pinned"
    if ref is not None and version_ref(ref, "query" if ("id" in q or "h" in q) else "path"):
        return "pinned"
    if ref is None and not marker and not srchost:
        return "skip"
    return "unpinned"


bad = 0
counts = {}
for f in files:
    with open(f, encoding="utf-8", errors="replace") as fh:
        for n, line in enumerate(fh, 1):
            urls = [m.group(0).rstrip(".,;:*!?") for m in URL.finditer(line)]
            if not urls:
                continue
            rest = URL.sub(" ", line)
            near = bool(SHA.search(rest) or TAG.search(rest))
            for url in urls:
                if classify(url) == "unpinned" and not near:
                    print("%s:%d: unpinned %s" % (os.path.relpath(f), n, url))
                    bad += 1
                    counts[f] = counts.get(f, 0) + 1
for f in sorted(counts):
    print("check-source-pins: %s: %d unpinned" % (os.path.relpath(f), counts[f]), file=sys.stderr)
print("check-source-pins: %d file(s), %d unpinned" % (len(files), bad), file=sys.stderr)
sys.exit(1 if bad else 0)
PY
