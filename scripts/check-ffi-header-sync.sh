#!/bin/sh
# Compare composition-ffi with the C header: function names, struct/enum types
# (pub #[repr(C)] in lib.rs vs typedef in the header) and CE_* constants.
# Scope: a header opaque forward typedef (`typedef struct NAME NAME;` with no
# body) is a handle whose layout C never sees, so it is exempt from the type
# comparison when lib.rs defines a pub type of that name at all (without
# #[repr(C)]); see the comment in the type comparison below. There is no
# exemption for constants: a CE_* constant defined in the header and not as a
# `pub const CE_*` in lib.rs is a real mismatch and stays listed as
# MISSING-CONST-IN-RUST, because lib.rs carries such values only as inline
# literals or composition_core items the C name cannot be checked against.
# Usage: check-ffi-header-sync.sh [--rust FILE] [--header FILE]
# Prints FFI-HEADER MISSING-IN-HEADER / MISSING-IN-RUST (functions),
# MISSING-TYPE-IN-HEADER / MISSING-TYPE-IN-RUST, MISSING-CONST-IN-HEADER /
# MISSING-CONST-IN-RUST and CONST-MISMATCH lines, then
# FFI-HEADER PASS (exit 0) or FFI-HEADER FAIL (exit 1; exit 2 on bad usage).
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
rust=$root/crates/composition-ffi/src/lib.rs
header=$root/crates/composition-ffi/include/composition_engine.h
while [ $# -gt 0 ]; do
	case $1 in
	--rust | --header)
		[ $# -ge 2 ] || { echo "missing value for $1" >&2; exit 2; }
		if [ "$1" = --rust ]; then rust=$2; else header=$2; fi
		shift 2
		;;
	*) echo "usage: $0 [--rust FILE] [--header FILE]" >&2; exit 2 ;;
	esac
done
[ -r "$rust" ] && [ -r "$header" ] || { echo "cannot read input files" >&2; exit 2; }

python3 -I -c '
import re, sys
rust = open(sys.argv[1], encoding="utf-8").read()
hdr = open(sys.argv[2], encoding="utf-8").read()

r = re.sub(r"/\*.*?\*/", "", rust, flags=re.S)
r = re.sub(r"//[^\n]*", "", r)
rnames = set(re.findall(r"\bextern\s+\"C\"\s+fn\s+([A-Za-z_]\w*)", r))
rnames |= set(re.findall(
    r"#\[\s*(?:unsafe\s*\(\s*)?no_mangle\s*\)?\s*\]\s*(?:pub(?:\([^)]*\))?\s+)?(?:unsafe\s+)?(?:extern\s+\"C\"\s+)?fn\s+([A-Za-z_]\w*)", r))

h = re.sub(r"/\*.*?\*/", "", hdr, flags=re.S)
h = re.sub(r"//[^\n]*", "", h)
# join continuation lines so #define bodies are one line
h = re.sub(r"\\[ \t]*\n", " ", h)

# header types: typedef struct/enum/union ... NAME;
htypes = set()
# opaque forward typedefs: `typedef struct NAME NAME;` with no body, so the
# struct tag is the typedef name and C only ever holds pointers to it.
hopaque = set()
for m in re.finditer(
        r"\btypedef\s+(?:struct|enum|union)\b[^;{]*?(?:\{(?:[^{}]|\{[^{}]*\})*\})?\s*([A-Za-z_]\w*)\s*;", h):
    htypes.add(m.group(1))
for m in re.finditer(r"\btypedef\s+struct\b[^;{}]*?\s+([A-Za-z_]\w*)\s*;", h):
    hopaque.add(m.group(1))

# header constants: object-like defines and enum members; function-like macros
hmacros = {}
hconst = {}
for m in re.finditer(r"^[ \t]*#[ \t]*define[ \t]+([A-Za-z_]\w*)(\([^)]*\))?[ \t]*(.*)$", h, flags=re.M):
    name, params, body = m.group(1), m.group(2), m.group(3).strip()
    if params is not None:
        hmacros[name] = ([a.strip() for a in params[1:-1].split(",")], body)
    elif name.startswith("CE_") and body:
        hconst[name] = body
for m in re.finditer(r"\benum\b[^;{]*\{([^{}]*)\}", h):
    prev = None
    for item in m.group(1).split(","):
        item = " ".join(item.split())
        if not item:
            continue
        if "=" in item:
            n, e = (x.strip() for x in item.split("=", 1))
        else:
            n, e = item, ("(%s) + 1" % prev) if prev else "0"
        if n.startswith("CE_"):
            hconst[n] = e
        prev = n

h = re.sub(r"^[ \t]*#[^\n]*", "", h, flags=re.M)
h = re.sub(r"extern\s+\"C\"\s*\{", "", h)
while True:
    n = re.sub(r"\{[^{}]*\}", "", h)
    if n == h:
        break
    h = n
h = h.replace("}", "")
hnames = set()
for stmt in h.split(";"):
    stmt = " ".join(stmt.split())
    if not stmt or stmt.startswith("typedef"):
        continue
    m = re.match(r"^[\w\s\*]*?\b([A-Za-z_]\w*)\s*\(", stmt)
    if m:
        hnames.add(m.group(1))

# rust types and constants
rtypes = set()
# every pub type/struct/enum/union name, with or without #[repr(C)]
rany = set(re.findall(r"\bpub\s+(?:struct|enum|union)\s+([A-Za-z_]\w*)", r))
rany |= set(re.findall(r"\bpub\s+type\s+([A-Za-z_]\w*)\s*=", r))
for m in re.finditer(
        r"#\[\s*repr\s*\(((?:[^()]|\([^()]*\))*)\)\s*\](?:\s*#\[[^\]]*\])*\s*pub(?:\([^)]*\))?\s+(?:struct|enum|union)\s+([A-Za-z_]\w*)", r):
    if re.search(r"\bC\b", m.group(1)):
        rtypes.add(m.group(2))
rconst = {}
for m in re.finditer(r"\bpub(?:\([^)]*\))?\s+const\s+(CE_\w+)\s*:\s*[^=;]+=\s*([^;]+);", r):
    rconst[m.group(1)] = " ".join(m.group(2).split())

def expand(e):
    for name, (params, body) in hmacros.items():
        for _ in range(50):
            m = re.search(r"\b" + re.escape(name) + r"\s*\(", e)
            if not m:
                break
            i, lvl, args, cur = m.end(), 1, [], ""
            while i < len(e):
                c = e[i]
                if c == "(":
                    lvl += 1
                elif c == ")":
                    lvl -= 1
                    if not lvl:
                        break
                if c == "," and lvl == 1:
                    args.append(cur)
                    cur = ""
                else:
                    cur += c
                i += 1
            if lvl:
                return None
            args.append(cur)
            b = body
            for p, a in zip(params, args):
                b = re.sub(r"\b" + re.escape(p) + r"\b", "(" + a.strip() + ")", b)
            e = e[:m.start()] + "(" + b + ")" + e[i + 1:]
    return e

def value(expr, table, seen=()):
    e = expand(expr)
    if e is None:
        return None
    e = re.sub(r"\x27(.)\x27", lambda m: str(ord(m.group(1))), e)
    e = re.sub(r"\(\s*(?:u?int(?:8|16|32|64)_t|unsigned|int|long|size_t|u8|u16|u32|u64|usize|i8|i16|i32|i64|isize)\s*\)", "", e)
    e = re.sub(r"\bu(8|16|32|64)::MAX\b", lambda m: str(2 ** int(m.group(1)) - 1), e)
    e = re.sub(r"\bas\s+\w+", "", e)
    e = re.sub(r"\b(0[xX][0-9a-fA-F]+|\d+)(?:[uU][lL]{0,2}|[lL]{1,2}[uU]?|(?:u|i)(?:8|16|32|64|size))?\b", r"\1", e)
    def sub(m):
        n = m.group(0)
        if re.fullmatch(r"0[xX][0-9a-fA-F]+", n) or n.isdigit():
            return n
        if n in seen or n not in table:
            return "?"
        v = value(table[n], table, seen + (n,))
        return "?" if v is None else "(%d)" % v
    e = re.sub(r"\b[A-Za-z_]\w*\b", sub, e)
    if "?" in e or not re.fullmatch(r"[0-9a-fA-FxX\s()+\-*|&<>~^]*", e):
        return None
    try:
        return int(eval(e, {"__builtins__": {}}, {}))
    except Exception:
        return None

mismatch = []
for n in sorted(set(rconst) & set(hconst)):
    rv, hv = value(rconst[n], rconst), value(hconst[n], hconst)
    if rv is None or hv is None:
        same = "".join(rconst[n].split()) == "".join(hconst[n].split())
        shown = (rconst[n], hconst[n])
    else:
        same = rv == hv
        shown = (rv, hv)
    if not same:
        mismatch.append("%s(rust=%s,header=%s)" % (n, shown[0], shown[1]))

mh = sorted(rnames - hnames)
mr = sorted(hnames - rnames)
th = sorted(rtypes - htypes)
# An opaque forward typedef in the header is a handle: C never sees its
# layout, it only passes pointers, so Rust may define it without #[repr(C)]
# and it will be absent from rtypes. Exempt it from MISSING-TYPE-IN-RUST
# only when lib.rs does define a pub type of that name; a rename on either
# side is still reported. ce_engine is this shape (typedef struct
# ce_engine ce_engine; / pub struct ce_engine(...), used via pointers).
tr = sorted(htypes - rtypes - {n for n in hopaque if n in rany})
ch = sorted(set(rconst) - set(hconst))
cr = sorted(set(hconst) - set(rconst))
if mh:
    print("FFI-HEADER MISSING-IN-HEADER: " + " ".join(mh))
if mr:
    print("FFI-HEADER MISSING-IN-RUST: " + " ".join(mr))
if th:
    print("FFI-HEADER MISSING-TYPE-IN-HEADER: " + " ".join(th))
if tr:
    print("FFI-HEADER MISSING-TYPE-IN-RUST: " + " ".join(tr))
if ch:
    print("FFI-HEADER MISSING-CONST-IN-HEADER: " + " ".join(ch))
if cr:
    print("FFI-HEADER MISSING-CONST-IN-RUST: " + " ".join(cr))
if mismatch:
    print("FFI-HEADER CONST-MISMATCH: " + " ".join(mismatch))
bad = mh or mr or th or tr or ch or cr or mismatch
ok = not bad and rnames
print("FFI-HEADER PASS" if ok else "FFI-HEADER FAIL")
sys.exit(0 if ok else 1)
' "$rust" "$header"
