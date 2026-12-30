#!/bin/sh
# Lint the layout of the Zephyr board-test apps under tests/board/*/ and
# tests/zephyr/*/. Usage: check-zephyr-apps.sh [repo-root]
# An app is a directory directly under one of those parents that holds
# CMakeLists.txt, prj.conf or a src/ directory. Only apps get the layout
# checks (required files, a source file, a west build line). Every directory
# under those parents still gets the content checks (no IPv4 address, no
# /dev/tty path, no password), so a directory that is not an app -- for
# example the out-of-tree board root tests/board/boards/, which holds
# board.yml, board.cmake and a device tree and has no prj.conf -- is not
# reported as a broken app while its files stay scanned for board
# addresses. See scripts/check-board-apps-index.sh for the same rule. The
# same holds for a SoC root (tests/board/soc: soc.yml under it, a
# CMakeLists.txt, no prj.conf and no src/).
# An app may have no src/ if it compiles a sibling's sources: its
# CMakeLists.txt then names at least one source file (*.c, *.cpp, *.cc, *.S,
# *.rs) by a relative path that leaves the app, and every such file exists.
# Only the arguments of target_sources, zephyr_sources and
# zephyr_library_sources (and their _ifdef forms) count. set() and
# get_filename_component() variables, ${CMAKE_CURRENT_SOURCE_DIR} and
# ${CMAKE_CURRENT_LIST_DIR} are followed; absolute paths and arguments with
# any other variable are ignored. if() blocks are not evaluated.
# Prints "ok <dir>" or "fail <dir>: <reason>" per directory; exits 1 on any
# failure.
# Shared source: if it names no such file, an app under tests/board may still
# have no src/ when its CMakeLists.txt names the src directory of a sibling app
# there, as ../<app>/src, optionally after ${CMAKE_CURRENT_SOURCE_DIR}/ or
# ${CMAKE_CURRENT_LIST_DIR}/ (and optionally followed by /<file>). Every
# directory so named must exist and hold a source file. Text after # does not
# count. Any other app without src/ fails.
set -u

root=${1:-$(cd "$(dirname "$0")/.." && pwd)}
status=0

is_app() {
    # A Zephyr SoC root (tests/board/soc: a CMakeLists.txt that Zephyr adds
    # for an extended SoC, and soc.yml below it) is not an app.
    if [ ! -f "$1/prj.conf" ] && [ ! -d "$1/src" ] &&
        [ -n "$(find "$1" -name soc.yml -type f | head -n 1)" ]; then
        return 1
    fi
    [ -f "$1/CMakeLists.txt" ] || [ -f "$1/prj.conf" ] || [ -d "$1/src" ]
}

has_source() {
    [ -n "$(find "$1" -type f \( -name '*.c' -o -name '*.cpp' -o -name '*.cc' -o -name '*.S' -o -name '*.rs' \) | head -n 1)" ]
}

# The sibling apps whose src/ $1/CMakeLists.txt names, one per line.
shared_siblings() {
    [ -f "$1/CMakeLists.txt" ] || return 0
    sed 's/#.*//' "$1/CMakeLists.txt" | tr ' \t\r()";' '\n\n\n\n\n\n\n' |
        sed -nE 's#^([$][{]CMAKE_CURRENT_(SOURCE|LIST)_DIR[}]/)?[.][.]/([A-Za-z0-9_-]+)/src(/.*)?$#\3#p' |
        sort -u | grep -vxF -- "${1##*/}"
}

# For the app $1, which has no src/ and names no source file outside itself:
# add to $reasons unless it is under tests/board and every sibling src/ it
# names holds a source file.
check_shared_source() {
    siblings=""
    if [ "${1%/*}" = "$root/tests/board" ]; then
        siblings=$(shared_siblings "$1")
    fi
    if [ -z "$siblings" ]; then
        reasons="$reasons missing src/ and CMakeLists.txt names no source file outside the app;"
        return
    fi
    for sibling in $siblings; do
        dir=${1%/*}/$sibling/src
        if [ ! -d "$dir" ] || ! has_source "$dir"; then
            reasons="$reasons missing src/ and ../$sibling/src is missing or has no source file;"
        fi
    done
}

# Print, one per line, the normalised form of every source file that
# $1/CMakeLists.txt names by a relative path leading outside the app $1.
outside_sources() {
    APP_ABS=$(cd "$1" && pwd) awk '
    # Collapse "." and ".." in an absolute path.
    function norm(p,    n, i, k, part, out, r) {
        n = split(p, part, "/")
        k = 0
        for (i = 1; i <= n; i++) {
            if (part[i] == "" || part[i] == ".") continue
            if (part[i] == "..") { if (k > 0) k--; continue }
            out[++k] = part[i]
        }
        r = ""
        for (i = 1; i <= k; i++) r = r "/" out[i]
        return r
    }
    # One pass, left to right. Substituted text is never scanned again, so a
    # value that refers back to its own name cannot loop. An unknown
    # reference stays as written.
    function expand(s,    out, name, val) {
        while (match(s, /[$][{][A-Za-z0-9_]+[}]/)) {
            name = substr(s, RSTART + 2, RLENGTH - 3)
            val = (name in var) ? var[name] : substr(s, RSTART, RLENGTH)
            out = out substr(s, 1, RSTART - 1) val
            s = substr(s, RSTART + RLENGTH)
        }
        return out s
    }
    function command(    i, j, n, v, item, full) {
        if (cmd == "set" && argc >= 2) {
            v = ""
            for (i = 2; i <= argc; i++) {
                if (arg[i] == "CACHE") return
                if (arg[i] == "PARENT_SCOPE") break
                v = v (i > 2 ? ";" : "") expand(arg[i])
            }
            var[arg[1]] = v
        } else if (cmd == "get_filename_component" && argc >= 3) {
            if (arg[3] == "ABSOLUTE" || arg[3] == "REALPATH")
                var[arg[1]] = expand(arg[2])
            else
                delete var[arg[1]]
        } else if (cmd ~ /^(target_sources|zephyr_sources|zephyr_library_sources)(_ifdef)?$/) {
            for (i = 1; i <= argc; i++) {
                n = split(expand(arg[i]), item, ";")
                for (j = 1; j <= n; j++) {
                    if (item[j] !~ /[.](c|cpp|cc|S|rs)$/) continue
                    if (item[j] ~ /^\// || index(item[j], "$")) continue
                    full = norm(app "/" item[j])
                    if (index(full, app "/") != 1) print full
                }
            }
        }
    }
    # End of a word: a command name outside parentheses, else an argument.
    function flush() {
        if (word == "" && !quoted) return
        if (depth == 0) cmd = tolower(word)
        else arg[++argc] = word
        word = ""
        quoted = 0
    }
    BEGIN {
        app = ENVIRON["APP_ABS"]
        var["CMAKE_CURRENT_SOURCE_DIR"] = "."
        var["CMAKE_CURRENT_LIST_DIR"] = "."
    }
    {
        line = $0 "\n"
        len = length(line)
        for (pos = 1; pos <= len; pos++) {
            c = substr(line, pos, 1)
            if (instr) {
                if (c == "\\") word = word substr(line, ++pos, 1)
                else if (c == "\"") instr = 0
                else word = word c
            } else if (c == "\"") {
                instr = 1
                quoted = 1
            } else if (c == "#") {
                flush()
                break
            } else if (c == "(") {
                flush()
                if (depth++ == 0) argc = 0
            } else if (c == ")") {
                flush()
                if (depth > 0 && --depth == 0) command()
            } else if (c == " " || c == "\t" || c == "\r" || c == "\n") {
                flush()
            } else {
                word = word c
            }
        }
    }
    ' "$1/CMakeLists.txt"
}

# Add to $reasons unless the app $1, which has no src/, compiles sources that
# exist outside it, or, naming no such file, shares a sibling's src/.
check_sibling_sources() {
    found=""
    missing=""
    if [ -f "$1/CMakeLists.txt" ]; then
        found=$(outside_sources "$1")
    fi
    if [ -z "$found" ]; then
        check_shared_source "$1"
        return
    fi
    rootabs=$(cd "$root" && pwd)
    while IFS= read -r src; do
        [ -f "$src" ] || missing="$missing ${src#"$rootabs"/}"
    done <<EOT
$found
EOT
    if [ -n "$missing" ]; then
        reasons="$reasons missing src/ and source file not found:$missing;"
    fi
}

check_app() {
    app=$1
    reasons=""
    if is_app "$app"; then
        for f in CMakeLists.txt prj.conf README.md; do
            [ -f "$app/$f" ] || reasons="$reasons missing $f;"
        done
        if [ ! -d "$app/src" ]; then
            check_sibling_sources "$app"
        elif ! has_source "$app/src"; then
            reasons="$reasons src/ has no source file;"
        fi
        if [ -f "$app/README.md" ] && ! grep -q 'west build' "$app/README.md"; then
            reasons="$reasons README.md has no west build command;"
        fi
    fi
    if grep -rIqE '(^|[^0-9.])([0-9]{1,3}\.){3}[0-9]{1,3}([^0-9.]|$)' "$app" 2>/dev/null; then
        reasons="$reasons contains an IPv4 address;"
    fi
    # /dev/ttyRPMSG* is the Linux rpmsg_tty node, not a UART path.
    if grep -rIhoE '/dev/tty[A-Za-z0-9_]*' "$app" 2>/dev/null |
        grep -qvE '^/dev/ttyRPMSG'; then
        reasons="$reasons contains /dev/tty;"
    fi
    if grep -rIqi 'password' "$app" 2>/dev/null; then
        reasons="$reasons contains password;"
    fi
    if [ -n "$reasons" ]; then
        reasons=${reasons# }
        reasons=${reasons%;}
        echo "fail $app: $reasons"
        status=1
    else
        echo "ok $app"
    fi
}

for parent in "$root/tests/board" "$root/tests/zephyr"; do
    [ -d "$parent" ] || continue
    for app in "$parent"/*/; do
        [ -d "$app" ] || continue
        check_app "${app%/}"
    done
done
exit "$status"
