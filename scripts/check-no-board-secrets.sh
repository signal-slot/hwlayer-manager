#!/bin/sh
# check-no-board-secrets.sh - fail if a branch adds board addresses or credentials.
#
# Project rule: no board addresses, host names, IPs, serial numbers, UART
# paths or credentials in any file or commit message.
#
# Run (needs git, grep, sed, a POSIX sh, and gzip for compressed files):
#   scripts/check-no-board-secrets.sh [BASE_REF]      # see "Base" below
#   scripts/check-no-board-secrets.sh FILE_OR_DIR...  # path form, see below
#   scripts/check-no-board-secrets.sh -- FILE_OR_DIR...  # path form, forced
#   scripts/check-no-board-secrets.test.sh            # self-test
#
# Scans the ADDED lines of `git diff BASE_REF...HEAD` and every line of the
# commit messages of `git log BASE_REF..HEAD`. Existing content is not scanned.
#
# Path form: when every argument is an existing regular file or directory,
# or the arguments follow a leading "--", EVERY line of each file is scanned
# with the same patterns, allowlist, exclusions and FIXTURES (matched on the
# path as given, a leading ./ removed). A directory argument expands to every
# regular file under it, recursively and sorted; an empty directory scans
# nothing and exits 0. No commit message is scanned and no base ref is
# needed. Hits print as "kind: file:line: text". Exit 0 clean, 1 hits, 2 if an
# argument after "--" is neither file nor directory, or if such an argument is
# mixed with others. One argument that is neither is a BASE_REF as below.
#
# Base: an explicit BASE_REF is used as given and exit 2 if it does not exist.
# With no argument the first of origin/main, main, refs/remotes/origin/HEAD
# that resolves to a commit is used (a checkout without origin/main, such as
# a plain clone of a topic branch, still works). If none resolves, the scan
# falls back to a FULL scan: the diff base is git's empty tree (two-dot
# `git diff EMPTY HEAD`, since three-dot needs a commit), so every line of
# every tracked file counts as added, and the messages of all commits in
# `git rev-list HEAD` are scanned. The base or mode used is printed to stderr.
# Exit status: 0 clean, 1 hit(s) (printed as "kind: file:line: text"),
# 2 usage error, 3 incomplete scan (see below).
#
# Compressed files: a *.gz or *.tgz file is decompressed with gzip and the
# decompressed lines are scanned, reported as "kind: file.gz:line: text"; path
# exclusions and FIXTURES match the path of the compressed file. In the diff
# form every .gz added or modified between the base and HEAD (every tracked
# one in a full scan) is read with `git show HEAD:path` and scanned in FULL,
# not only its changed lines. Only HEAD is read: an earlier version of a file
# inside the branch is not. A .gz that cannot be decompressed (corrupt, empty,
# trailing garbage) or a missing gzip program prints
# "check-no-board-secrets: cannot scan <path>: <reason>" on stderr and the
# exit status is 3, also when there are hits (they are still printed).
#
# Binary files: a file (or decompressed content) with a NUL byte is binary if
# its extension is a known binary one (.jpg, .png, ...) or, for an extension
# that is neither that nor a known text one, more than a tenth of its non-NUL
# bytes are control bytes. It prints "not scanned (binary): <path>" on stderr
# and does not change the exit status; pictures get no text recognition. Every
# other file is scanned (a .tar inside .gz included).
# NUL bytes: text that holds any is scanned twice, with the NULs deleted (finds
# a value split by NULs, UTF-16 included) and with each read as a space (keeps
# the word boundary of a value that follows a NUL).
#
# Patterns:
#   ipv4      a.b.c.d dotted quad
#   tty       /dev/tty* and /dev/serial/by-id paths (ttyUSB, ttyACM, ...);
#             a name directly followed by <, $ or { is a placeholder
#             (/dev/ttyUSB<n>, /dev/ttyACM$N) and is allowed
#   serial    'serial' / 'Serial Number' / 'serial_no' followed by an
#             8-digit number (Toradex-style board serial), e.g.
#             "Serial Number: 12345678", "serial=12345678"
#   hostname  Toradex default host name that embeds the board serial:
#             (verdin|colibri|apalis|aquila|smarc)-<soc>-<8 digits>, case
#             insensitive, whole token (e.g. verdin-imx95-NNNNNNNN).
#             'verdin-imx95' or 'verdin-imx95 board' alone are allowed
#   mac       xx:xx:xx:xx:xx:xx (also with '-')
#   user@host user@host, host starting with a letter
#   ssh-key   -----BEGIN ... PRIVATE KEY-----
#   secret    password=, passwd=, token=, secret=, api_key= followed by a value
#
# Allowlist (deliberate, kept small):
#   - IPv4: lines containing 0.0.0.0 or 127.0.0.1; any IPv4 in Cargo.lock or
#     under a vendor/ directory (dependency versions such as 1.2.3.4 look
#     like addresses).
#   - user@host: git@github.com, git@gitlab.com, noreply addresses
#     (e.g. noreply@anthropic.com) and Co-Authored-By/Signed-off-by lines.
#   - secret: values starting with $, < or { (placeholders).
#   - Any line containing the marker "secrets-ok" is ignored (use sparingly,
#     only for documented non-board examples such as RFC 5737 addresses).
#   - This script, its test (which also tests check-no-farm-ids.sh) and the
#     sibling scripts/check-no-farm-ids.sh are not scanned (they spell out
#     the patterns). Exact paths, no globs.
#   - scripts/testdata/ (the one directory exception): fake fixture data for
#     the self-tests of the scrubber scripts. Nothing else is excluded by
#     directory; other self-test files use the FIXTURES table below.
#
# False-positive rules added for the user@host pattern (each is narrow; see
# benign_sed and uh_line_ok below):
#   - A YAML step line "uses: owner/repo[/path]@ref" (GitHub Actions) is
#     skipped as a whole. A line that runs ssh to a host is not.
#   - "actions/NAME@vN" anywhere (prose in commit messages, for example).
#   - Display-mode strings: "WxH@Hz", "WxH@R", "NAME@HZ" and "<digits>x<digits>@<digits>[.<digits>]"
#     and the same shapes with a unit: "WxH@HZHz", "WxH@N.NNNHz", "<digits>x<digits>@<digits>[.<digits>]Hz"
#     (1920x1080@60, 1280x720@59.94). Only a user part that is a mode spec and
#     a host part that is a rate match; "root@board7" is still flagged.
#   - Literal placeholders: "user@host" and the same login truncated at a word
#     boundary ("user@h", as scan reports and prose quoting one spell it; the
#     boundary rules keep "user@hostile" and a dotted domain flagged),
#     "repo@commit", "repo@pin", "line@tag" (the citation form file:line@tag), "a@b.c", and any @example.com, @example.org,
#     @example.net, @example.invalid address.
#   - Placeholder hosts: any user at the literal host word host, HOST, hostname or
#     HOSTNAME, whole word only (a name that merely starts or ends with
#     "host", or a dotted host, stays flagged). A host written <...>, ${...} or
#     $VAR never matches the pattern, which needs a letter after the at sign.
#     Real-looking values (a board name such as verdin-imx95) are flagged.
#   - "name@commit" pins: @ followed only by hex digits ("imx-sm@af1e3702"),
#     device-tree unit addresses ("port@0/1", "phy@c"), the "@N" and "@NN" placeholders and
#     systemd instance names (getty, serial-getty, modprobe). These rules are
#     NOT applied to a line that mentions ssh, scp, sftp or rsync, so
#     an ssh target with a hex-only host name stays flagged.
#   - systemd unit instances with their unit suffix, "NAME@INSTANCE.service"
#     (also .socket, .target, .timer; getty@tty1.service, foo@bar1.socket),
#     as check-no-farm-ids.sh's ALLOW list does. The instance part has no
#     dot, so a dotted host name ending in ".service" is not blanked, and
#     ".services" (a real TLD) is not a unit suffix. Applied on ssh lines
#     too: a unit name is never an ssh target, and any other ssh target on
#     the line is still reported.
#   - name@HOST for an exact public mailing-list or archive domain
#     (lists.freedesktop.org, vger.kernel.org, lore.kernel.org,
#     mail-archive.com, lists.infradead.org, lists.linaro.org,
#     lists.debian.org, lists.zephyrproject.org, lists.automotivelinux.org); not on ssh/scp/sftp/rsync
#     lines, and only the user@host check is affected.
#   - Source-citation tag "@TDX" (the pinned Toradex kernel, see the docs
#     that define it): "file:line@TDX", "name.c:122,1089@TDX", ":707-710@TDX"
#     or "<digits>@TDX", whole tag only. Any other @-suffix stays flagged.
#   - A kernel mailing-list archive URL (lore.kernel.*) whose message id
#     contains "@".
# Placeholder allow-list (documentation values; applied per token, so a real
# value on the same line is still reported):
#   - ipv4: RFC 5737 ranges 192.0.2.0/24, 198.51.100.0/24, 203.0.113.0/24.
#     (0.0.0.0 and 127.0.0.1 are allowed as above; x.x.x.x-style forms and
#     IPv6 under 2001:db8::/32 are not matched by any pattern.)
#   - user@host: both parts one of user, root, host, board, target, example,
#     your-board (so "root@board7" is still flagged); any host ending in
#     .example, .invalid or .test.
#   - mac: an all-00 address (00:00:00:00:00:00); xx octets are not hex and
#     never match.
#   - Per-line opt-out: a line containing "secrets-check: allow" is skipped
#     (same effect as "secrets-ok").
# Other false-positive rules:
#   - mac: all six groups must use the same separator, so a time range such as
#     "19:44:22-19:45:12" is not a MAC address.
#   - tty: /dev/ttyRPMSG* is the Linux rpmsg_tty driver node, not a UART.
#   - secret: Rust code of the readiness type ReadyToken is not a credential.
#     Blanked before the check: "token = NAME(" (a constructor or call
#     result, e.g. "const U: ReadyToken = ReadyToken(8);"), "token = 0;" or
#     "token = 0," (C or Rust code: spaces round "=", a plain integer, then
#     ; or ,), "had_token = self.", "let token = if ",
#     and a "_token = " integer literal with a Rust suffix ("next_token = 100u64").
#     Any other credential on the same line is still reported.
#   - secret: "token=<digits>" on a "ce: readiness case=<name> ..." console
#     log line (the integer ReadyToken counter of the two-plane readiness
#     scenario) is blanked; other credentials on that line, and token=<digits>
#     anywhere else, are still reported.
#   - secret: the literal "token=harness" on a "replaced_gate route=..."
#     log line (the replaced-drop gate's token-source label) is blanked;
#     any other token= value on that line is still reported.
#   - FIXTURES below: sample values another script's self-test writes on
#     purpose and documented format strings that look like a pattern, allowed
#     per file and per text only. An entry "commit:<sha>" (7+ hex digits)
#     names a commit message: it matches the commit whose full sha starts
#     with those digits, independent of git's abbreviation length. Hits in
#     commit messages are printed as commit:<12-digit sha>:<line>.

# --c7 BASE_REF [PATH...]: opt-in, reproduces the plan's acceptance grep c7
#   git diff BASE_REF -- PATHS | grep -Ei '<c7 pattern>'
# over the added lines only. Default PATHS: README.md CONTRIBUTING.md
# docs/imx95-zephyr-feasibility.md docs/imx95-zephyr tests/board.
# Prints "fail <file>: <line>" per hit, "ok" when clean. Exit 0/1/2 as usual.
if [ "${1:-}" = "--c7" ]; then
    if [ "$#" -lt 2 ]; then
        echo "usage: $0 --c7 BASE_REF [PATH...]" >&2
        exit 2
    fi
    c7base=$2
    shift 2
    git rev-parse --verify --quiet "$c7base^{commit}" >/dev/null || {
        echo "check-no-board-secrets: unknown base ref: $c7base" >&2
        exit 2
    }
    if [ "$#" -eq 0 ]; then
        set -- README.md CONTRIBUTING.md docs/imx95-zephyr-feasibility.md docs/imx95-zephyr tests/board
    fi
    c7out=$(mktemp "${TMPDIR:-.}/nbs-c7.XXXXXX") || exit 2
    trap 'rm -f "$c7out"' EXIT HUP INT TERM
    git -c core.quotepath=off diff --no-color --no-ext-diff "$c7base" -- "$@" |
    while IFS= read -r l; do
        case $l in
        "+++ /dev/null") file= ;;
        "+++ b/"*) file=${l#"+++ b/"} ;;
        "+"*) printf '%s\t%s\n' "$file" "${l#+}" ;;
        esac
    done |
    grep -Ei '([0-9]{1,3}\.){3}[0-9]{1,3}|/dev/tty|password|@[a-z0-9-]+\.' |
    sed 's/^/fail /; s/\t/: /' >"$c7out"
    if [ -s "$c7out" ]; then
        cat "$c7out"
        exit 1
    fi
    echo ok
    exit 0
fi
# Path form: every argument is an existing regular file or directory, or the
# arguments follow a leading "--". Whole files are scanned; no commit
# messages. A directory expands to every regular file under it (recursive,
# sorted).
filemode=0
dashdash=0
if [ "${1:-}" = "--" ]; then
    shift
    filemode=1
    dashdash=1
    if [ "$#" -eq 0 ]; then
        echo "usage: $0 -- FILE_OR_DIR..." >&2
        exit 2
    fi
    for a in "$@"; do
        [ -f "$a" ] || [ -d "$a" ] || {
            echo "check-no-board-secrets: not a file or directory: $a" >&2
            exit 2
        }
    done
elif [ "$#" -ge 1 ]; then
    allpaths=1
    for a in "$@"; do
        [ -f "$a" ] || [ -d "$a" ] || allpaths=0
    done
    [ "$allpaths" -eq 1 ] && filemode=1
fi
if [ "$filemode" -eq 1 ]; then
    argsfile=$(mktemp "${TMPDIR:-/tmp}/nbs-args.XXXXXX") || exit 2
    for a in "$@"; do
        if [ -d "$a" ]; then
            find "$a" -type f | LC_ALL=C sort >>"$argsfile"
        else
            printf '%s\n' "$a" >>"$argsfile"
        fi
    done
    set --
    while IFS= read -r a; do
        set -- "$@" "$a"
    done <"$argsfile"
    rm -f "$argsfile"
    if [ "$#" -eq 0 ]; then
        echo "check-no-board-secrets: no files to scan" >&2
        echo ok
        exit 0
    fi
fi
if [ "$filemode" -eq 0 ] && [ "$#" -gt 1 ]; then
    echo "usage: $0 [BASE_REF] | FILE... | -- FILE..." >&2
    exit 2
fi
tab=$(printf '\t')
full=0
if [ "$filemode" -eq 1 ]; then
    base= log_range= desc="files"
elif [ "$#" -eq 1 ]; then
    base=$1
    git rev-parse --verify --quiet "$base^{commit}" >/dev/null || {
        echo "check-no-board-secrets: unknown base ref: $base" >&2
        exit 2
    }
else
    base=
    for cand in origin/main main refs/remotes/origin/HEAD; do
        if git rev-parse --verify --quiet "$cand^{commit}" >/dev/null; then
            base=$cand
            break
        fi
    done
    if [ -z "$base" ]; then
        full=1
        base=$(git hash-object -t tree /dev/null) || exit 2
        echo "check-no-board-secrets: no base ref found (origin/main, main, origin/HEAD); full scan of HEAD" >&2
    else
        echo "check-no-board-secrets: no argument; using base $base" >&2
    fi
fi
if [ "$filemode" -eq 1 ]; then
    :
elif [ "$full" -eq 1 ]; then
    log_range=HEAD
    desc="full scan of HEAD"
else
    log_range="$base..HEAD"
    desc="$base...HEAD"
fi
# Bytes, not characters: a byte that is invalid in the user's locale must not
# make grep treat the stream as binary and drop its lines.
LC_ALL=C
export LC_ALL
unset GZIP

work=$(mktemp -d "${TMPDIR:-.}/nbs.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM
raw=$work/raw
stream=$work/stream
hits=$work/hits
errors=$work/errors

# scan_error PATH REASON: something could not be scanned; exit 3 at the end.
scan_error() {
    echo "check-no-board-secrets: cannot scan $1: $2" >&2
    echo "$1" >>"$errors"
}

has_nul() {
    [ "$(wc -c <"$1")" -ne "$(tr -d '\000' <"$1" | wc -c)" ]
}

# is_binary NAME FILE: see "Binary files" in the header.
is_binary() {
    has_nul "$2" || return 1
    case $1 in
    *.txt | *.log | *.md | *.err | *.out | *.json | *.csv | *.yml | *.yaml | \
        *.toml | *.conf | *.sh | *.py | *.rs | *.c | *.h) return 1 ;;
    *.[Jj][Pp][Gg] | *.[Jj][Pp][Ee][Gg] | *.[Pp][Nn][Gg] | *.[Gg][Ii][Ff] | \
        *.[Bb][Mm][Pp] | *.[Ww][Ee][Bb][Pp] | *.[Tt][Ii][Ff] | *.[Tt][Ii][Ff][Ff] | \
        *.ico | *.pdf | *.mp4 | *.webm | *.mkv | *.avi | *.ppm | *.raw | \
        *.ttf | *.otf | *.woff | *.woff2 | *.zip | *.xz | *.bz2 | *.zst | *.7z | \
        *.bin | *.img | *.dtb | *.dtbo | *.o | *.a | *.so | *.elf | *.ko | \
        *.wasm | *.pyc) return 0 ;;
    esac
    # NULs are left out of both counts: UTF-16 text is about half NULs.
    nonul=$(tr -d '\000' <"$2" | wc -c)
    ctl=$(tr -dc '\001-\010\016-\032\034-\037' <"$2" | wc -c)
    [ $((ctl * 10)) -gt "$nonul" ]
}

# prepare PATH FILE: FILE holds the bytes of PATH. Sets src to the file whose
# lines are to be scanned; returns 1 (after saying why) if there is none.
prepare() {
    src=$2
    inner=$1
    case $1 in
    *.[Gg][Zz] | *.[Tt][Gg][Zz])
        if ! command -v gzip >/dev/null 2>&1; then
            scan_error "$1" "gzip program not found"
            return 1
        fi
        if ! gzip -dc <"$2" >"$work/plain" 2>"$work/gzerr"; then
            scan_error "$1" "$(sed -n '/./{p;q;}' "$work/gzerr")"
            return 1
        fi
        src=$work/plain
        inner=${1%.*}
        case $1 in *.[Tt][Gg][Zz]) return 0 ;; esac
        case $inner in *.tar) return 0 ;; esac
        ;;
    esac
    if is_binary "$inner" "$src"; then
        echo "not scanned (binary): $1" >&2
        return 1
    fi
}

# plus_lines PATH: present stdin as an all-added diff of PATH.
plus_lines() {
    printf '+++ b/%s\n@@ -0,0 +1 @@\n' "$1"
    while IFS= read -r l || [ -n "$l" ]; do
        printf '+%s\n' "$l"
    done
}
# as_added PATH FILE: present FILE as an all-added diff of PATH, so the loop
# below, its exclusions and every pattern apply unchanged. NULs: see header.
as_added() {
    tr -d '\000' <"$2" | plus_lines "$1"
    ! has_nul "$2" || tr '\000' ' ' <"$2" | plus_lines "$1"
}
file_lines() {
    for f in "$@"; do
        p=$f
        while :; do
            case $p in ./*) p=${p#./} ;; *) break ;; esac
        done
        prepare "$p" "$f" || continue
        as_added "$p" "$src"
    done
}

# Diff form: handle the files git would not show as lines (compressed ones and
# those it calls binary). "$@" becomes the pathspecs to leave out of the diff;
# the lines of compressed files are collected in $work/extra.
tab=$(printf '\t')
: >"$work/extra"
if [ "$filemode" -eq 0 ]; then
    if [ "$full" -eq 1 ]; then
        set -- "$base" HEAD
    else
        set -- "$base...HEAD"
    fi
    git -c core.quotepath=off -c diff.relative=false diff --numstat \
        --no-renames --diff-filter=AMT "$@" >"$work/names" || exit 2
    set --
    while IFS="$tab" read -r added deleted path; do
        case $path in
        *.[Gg][Zz] | *.[Tt][Gg][Zz] | *.[Gg][Zz]\" | *.[Tt][Gg][Zz]\") gz=1 ;;
        *) gz=0 ;;
        esac
        [ "$gz" -eq 1 ] || [ "$added" = - ] || continue
        case $path in
        \"*)
            scan_error "$path" "file name that git quotes"
            continue
            ;;
        esac
        # Regular files only (no symbolic link or submodule).
        case $(git ls-tree --full-tree HEAD -- ":(literal)$path") in
        100*) ;;
        *) continue ;;
        esac
        if ! git show "HEAD:$path" >"$work/blob"; then
            scan_error "$path" "git show failed"
        elif prepare "$path" "$work/blob"; then
            # Text that git calls binary stays in the diff (--text below).
            [ "$gz" -eq 1 ] || continue
            as_added "$path" "$src" >>"$work/extra"
        fi
        set -- "$@" ":(top,exclude,literal)$path"
    done <"$work/names"
fi
added_diff() {
    if [ "$filemode" -eq 1 ]; then
        file_lines "$@"
        return
    fi
    if [ "$full" -eq 1 ]; then
        set -- "$base" HEAD -- ':(top)' "$@"
    else
        set -- "$base...HEAD" -- ':(top)' "$@"
    fi
    git -c core.quotepath=off -c diff.relative=false diff -U0 --text --no-color \
        --no-ext-diff --no-textconv "$@" >"$work/diff" ||
        scan_error "$desc" "git diff failed"
    # Both readings of NULs; the second pass repeats the headers, so its line
    # numbers are the same.
    tr -d '\000' <"$work/diff"
    ! has_nul "$work/diff" || tr '\000' ' ' <"$work/diff"
    cat "$work/extra"
}

# Stream format: "<where>:<line><TAB><text>"; where is a path or commit:<sha>.
# Added lines of the diff.
added_diff "$@" |
while IFS= read -r l; do
    case $l in
    "+++ /dev/null") file= ;;
    "+++ b/"*)
        # git ends a header path that holds a space with a tab.
        file=${l#"+++ b/"}
        file=${file%"$tab"}
        ;;
    "@@ "*)
        n=${l#*+}
        n=${n%% *}
        n=${n%%,*}
        ;;
    "+"*)
        case $file in
        scripts/check-no-board-secrets.sh | scripts/check-no-board-secrets.test.sh | \
            scripts/check-no-board-secrets-filearg.test.sh | \
            scripts/check-no-farm-ids.sh) ;;
        # scripts/testdata/ holds deliberately fake secrets (fake IPs, MACs,
        # UART paths) that the self-tests of the scrubbers must contain.
        # Excluded as one directory; patterns are not loosened. Never put
        # real data there.
        scripts/testdata/*) ;;
        # FIXTURES: exact paths that deliberately contain fake addresses,
        # MACs, serials, UART paths or prompts. One file, one reason; no
        # globs. Add a file only with a reason here and in the README.
        #  redact-board-log.sh / .test.sh: the redactor spells out the
        #    patterns it removes and its test feeds it fake board data.
        #  check-sow-risks.test.sh, board-run-bundle-scenarios.test.sh,
        #    metrics-page-skeleton.test.sh: self-tests that plant a fake
        #    address/MAC to prove another checker or scrubber rejects it.
        #  scrub-kms-dump.test.sh, scrub-kms-dump-README.md: the fake host
        #    name the scrubber must remove.
        #  check-commit-msg-secrets.sh: sibling checker that spells out the
        #    credential pattern as a regex.
        #  liftoff-report-lint-README.md: explains a four-part version string
        #    that looks like an IPv4 address.
        scripts/redact-board-log.sh | scripts/redact-board-log.test.sh | \
            scripts/check-sow-risks.test.sh | \
            scripts/board-run-bundle-scenarios.test.sh | \
            scripts/metrics-page-skeleton.test.sh | \
            scripts/scrub-kms-dump.test.sh | scripts/scrub-kms-dump-README.md | \
            scripts/check-commit-msg-secrets.sh | \
            scripts/liftoff-report-lint-README.md) ;;
        *) printf '%s:%s\t%s\n' "$file" "$n" "${l#+}" ;;
        esac
        n=$((n + 1))
        ;;
    esac
done >"$raw"

# Commit messages (none in the path form).
# The stream keys a message by its FULL sha (git rev-list output), so a
# "commit:" FIXTURES entry never depends on how many digits git's abbreviation
# uses in a given clone (core.abbrev, object count). report() prints 12 digits.
# MSG_ALLOW: full 40-digit shas whose MESSAGE is not scanned. History is not
# rewritten, so an old message that quotes a placeholder stays; only that one
# message is skipped, every other commit and every file is still scanned.
# One sha per line, each with the reason. Never add a real board identifier.
MSG_ALLOW='
# 5bfd5047: message cites "file:line@tag", the placeholder shape of a source
# citation (like file:line@TDX); no login, host, address or credential.
5bfd5047017574bbf5ba0710a84819cff92b2e25
'
msg_allowed() {
    printf '%s\n' "$MSG_ALLOW" | grep -qx "$1"
}
[ "$filemode" -eq 1 ] || for c in $(git rev-list "$log_range"); do
    msg_allowed "$c" && continue
    s=$c
    git log -1 --format=%B "$c" |
    {
        i=1
        while IFS= read -r l; do
            printf 'commit:%s:%s\t%s\n' "$s" "$i" "$l"
            i=$((i + 1))
        done
    }
done >>"$raw"

grep -v -e "secrets-ok" -e "secrets-check: allow" "$raw" >"$stream"
: >"$hits"

# Fixture allowlist: "path|extended regex|reason". A stream line of exactly
# this file whose text matches the regex is dropped before every check. These
# are sample secrets that the Zephyr-app check's self-test must contain to
# prove that check rejects them. The same text in any other file is reported.
# commit:104b18a51006 (2026-12-13): a placeholder login in another plan commit
# message, which cannot be rewritten; only that text in that message is allowed.
# The docs/replaced-drop-* pages and scripts/replaced-drop-run.test.sh (added
# 2026-12-19): all quote the harness replaced-gate summary format string
# "token=harness" - the readiness token's name in that scenario, not a
# credential. They are allowlisted per file and per text.
FIXTURES='scripts/check-zephyr-apps.test.sh|192\.168\.1\.5|private-range sample the Zephyr-app check must reject
scripts/check-zephyr-apps.test.sh|/dev/ttyUSB0|serial path the Zephyr-app check must reject
scripts/check-zephyr-apps.test.sh|Password=x|credential sample the Zephyr-app check must reject
scripts/board-run-bundle.test.sh|10\.9\.8\.7|fake board address the bundle scrubber must remove
scripts/board-run-bundle.test.sh|aa:bb:cc:dd:ee:ff|fake MAC the bundle scrubber must remove
scripts/check-m2-acceptance.test.sh|10\.20\.30\.40|fake address the M2 acceptance check must reject
scripts/check-m2-acceptance.test.sh|/dev/ttyUSB0|fake UART path the M2 acceptance check must reject
scripts/check-m3-report.test.sh|10\.20\.30\.40|fake address the M3 report check must reject
scripts/check-m3-report.test.sh|aa:bb:cc:dd:ee:ff|fake MAC the M3 report check must reject
scripts/check-m3-report.test.sh|root@verdinhost|fake ssh target the M3 report check must reject
crates/composition-drm/examples/mode_test.rs|NAME@HZ|mode_test option syntax NAME@HZ, not an ssh target
crates/composition-drm/examples/mode_test.rs|--mode x@fast|mode_test malformed-option sample, not an ssh target
scripts/check-no-farm-ids.test.sh|ip="10\.1\.2\.3"|fake IPv4 the farm-id check must reject
scripts/check-no-farm-ids.test.sh|192\.0\.2\.7|RFC 5737 documentation range sample
scripts/check-no-farm-ids.test.sh|1\.2\.3\.4|lockfile version that must not be flagged
scripts/check-no-farm-ids.test.sh|password=changeme|placeholder credential sample
scripts/check-no-farm-ids.test.sh|let token = abc123|credential sample that must stay flagged
scripts/check-no-farm-ids.test.sh|dri-devel@lists|mailing-list address next to an ssh target sample
scripts/check-no-farm-ids.test.sh|root@board\.t""s\.net|placeholder tailnet login the farm-id check must allow, spelled split
scripts/scrub-kms-dump.test.sh|[Vv][Ee][Rr][Dd][Ii][Nn]-[Ii][Mm][Xx]95-12345678|made-up Toradex host name the KMS-dump scrubber must replace
scripts/scrub-kms-dump.test.sh|colibri-imx8x-87654321|made-up Toradex host name the KMS-dump scrubber must replace
scripts/scrub-kms-dump.test.sh|apalis-imx8-00000001|made-up Toradex host name the KMS-dump scrubber must replace
scripts/scrub-kms-dump-README.md|verdin-imx95-12345678|made-up Toradex host name in the KMS-dump scrubber docs
commit:4ae432f|/dev/ttyS devices|old commit message naming the ttyS device family, not a device path
commit:2bc997c|The fixture 10\.1\.2\.3 was one literal|old commit message quoting a fake documentation address, not a board address
commit:561e91b|words to .user@h.|old commit message quoting a prose fragment, not an ssh target
commit:5bfd504|file:line@tag|old commit message quoting the source-citation placeholder, not an ssh target
commit:104b18a51006|root@board-1|placeholder login quoted in another plan commit message, not a board login
scripts/check-no-farm-ids-README.md|`token=abcdefgh`|documented credential-shaped example of the farm-id scanner, not a secret
docs/replaced-drop-reterminal-2026-12-16.md|token=harness|harness replaced-gate summary field token=harness (readiness token name), not a credential
docs/replaced-drop-route-source.md|token=harness|documents the harness replaced-gate summary format string, token=harness is not a credential
docs/replaced-drop-rpi4-2026-12-16.md|token=harness|same harness replaced-gate summary field as the reterminal page, not a credential
docs/replaced-drop-rpi5-2026-12-16.md|token=harness|same harness replaced-gate summary field as the reterminal page, not a credential
docs/replaced-drop-stm32mp257f-dk-2026-12-16.md|token=harness|same harness replaced-gate summary field as the reterminal page, not a credential
scripts/replaced-drop-run.test.sh|token=harness|fake board script prints the harness summary format string token=harness, not a credential'
printf '%s\n' "$FIXTURES" | while IFS='|' read -r fpath fre freason; do
    printf '%s\n' "$fpath" >>"$work/fx-paths"
    printf '%s\n' "$fre" >>"$work/fx-res"
done
n_fx=$(wc -l <"$work/fx-paths")
i=1
while [ "$i" -le "$n_fx" ]; do
    fpath=$(sed -n "${i}p" "$work/fx-paths")
    fre=$(sed -n "${i}p" "$work/fx-res")
    # "commit:<sha prefix>" (7+ hex digits) matches the commit whose full sha
    # starts with that prefix, whatever abbreviation length the clone uses.
    case $fpath in
    commit:*) fkey="${fpath}[0-9a-f]*" ;;
    *) fkey=$fpath ;;
    esac
    grep -vE "^${fkey}:[0-9]+${tab}.*(${fre})" "$stream" >"$work/fx-next" || true
    mv "$work/fx-next" "$stream"
    i=$((i + 1))
done

# --- user@host false-positive filtering (see header) ---
# Always safe, even on a line that mentions ssh: placeholders and action refs.
# B: what may follow a blanked name: not a further name character, and a '.'
# only at the end of a sentence (so a hex-looking host with a domain is still a host).
B='(\.?$|\.?[^A-Za-z0-9_.-])'
safe_sed='s#actions/[A-Za-z0-9_.-]+@v[0-9][A-Za-z0-9.]*# #g;
s#(^|[^A-Za-z0-9_])(user@host|user@h|repo@commit|repo@pin|line@tag)'"$B"'# #g;
s#[A-Za-z0-9_.-]+@example\.(com|org|net|invalid)# #g;
s#[A-Za-z0-9_.-]+@b\.c# #g;
s#[A-Za-z0-9_.-]+@(host|HOST|hostname|HOSTNAME)'"$B"'# #g;
s#(^|[^A-Za-z0-9_.-])(user|root|host|board|target|example|your-board)@(user|root|host|board|target|example|your-board)'"$B"'#\1 #g;
s#[A-Za-z0-9_.-]+@([A-Za-z0-9-]+\.)*(example|invalid|test)'"$B"'# #g;
s#(^|[^A-Za-z0-9_.-])(WxH|[0-9]+x[0-9]+)@(Hz|R|HZ(Hz)?|N+(\.N+)?(Hz)?|[0-9]+(\.[0-9]+)?)'"$B"'#\1 #g;
s#(^|[^A-Za-z0-9_.-])(WxH|[0-9]+x[0-9]+)@(HZ|N+(\.N+)?|[0-9]+(\.[0-9]+)?)Hz'"$B"'#\1 #g;
s#(^|[^A-Za-z0-9_.-])NAME@HZ'"$B"'#\1 #g;
s#(^|[^A-Za-z0-9_.-])[A-Za-z0-9_-]+@[A-Za-z0-9_:-]+\.(service|socket|target|timer)'"$B"'#\1 #g;
s#@sha256:[A-Za-z0-9<>]+# #g;
s#(^|[^A-Za-z0-9_])(file:line|[A-Za-z0-9_.-]+:[0-9][0-9,:-]*|:[0-9][0-9,-]*|[0-9])@TDX'"$B"'#\1 #g;
s#https?://lore\.kernel\.[A-Za-z0-9./-]*/[^ ]*@[A-Za-z0-9.-]+# #g'
# Public mailing-list and archive hosts (exact domains; a sub-domain or a
# longer name does not match). Like shape_sed, not applied to ssh lines.
ml_hosts='lists\.automotivelinux\.org|lists\.freedesktop\.org|vger\.kernel\.org|lore\.kernel\.org|mail-archive\.com|lists\.infradead\.org|lists\.linaro\.org|lists\.debian\.org|lists\.zephyrproject\.org'
# Only for lines without ssh/scp/sftp/rsync: pins, DT unit addresses, units.
shape_sed='s#@[0-9a-f]{1,40}'"$B"'# #g;
s#@NN?'"$B"'# #g;
s#(serial-getty|getty|modprobe)@[A-Za-z0-9]+# #g;
s#[A-Za-z0-9_.-]+@('"$ml_hosts"')'"$B"'# #g'
uh_re='[A-Za-z0-9_][A-Za-z0-9._-]*@[A-Za-z][A-Za-z0-9-]*'
uh_yaml_uses='^[[:space:]]*(-[[:space:]]+)?uses:[[:space:]]*[A-Za-z0-9_.-]+/[A-Za-z0-9_./-]+@[A-Za-z0-9_./-]+[[:space:]]*(#.*)?$'
# Without ssh/scp/sftp/rsync on the line a user@host needs a dotted host with a
# TLD or an IPv4 address, so prose such as "we@c8d00e2" or "reg@addr" is not a hit.
uh_host_re='[A-Za-z0-9_][A-Za-z0-9._-]*@([A-Za-z0-9][A-Za-z0-9-]*\.)+[A-Za-z]{2,}|[A-Za-z0-9_][A-Za-z0-9._-]*@([0-9]{1,3}\.){3}[0-9]{1,3}'
remote_cmd='(^|[^A-Za-z])(ssh|scp|sftp|rsync)([^A-Za-z]|$)'

# Reads stream lines that matched uh_re; prints those still matching after
# the benign shapes are blanked out.
uh_filter() {
    while IFS= read -r l; do
        t=${l#*"$tab"}
        if printf '%s\n' "$t" | grep -Eq "$uh_yaml_uses"; then continue; fi
        r=$(printf '%s\n' "$t" | sed -E "$safe_sed; $safe_sed")
        if printf '%s\n' "$r" | grep -Eq "$remote_cmd"; then
            pat=$uh_re
        else
            r=$(printf '%s\n' "$r" | sed -E "$shape_sed; $shape_sed")
            pat=$uh_host_re
        fi
        if printf '%s\n' "$r" | grep -Eq "$pat"; then printf '%s\n' "$l"; fi
    done
}

# report KIND: reads matching stream lines, appends "KIND: where: text".
# A commit is printed with a fixed 12-digit sha (deterministic across clones).
report() { sed -E "s/^commit:([0-9a-f]{12})[0-9a-f]*:/commit:\1:/; s/^/$1: /; s/$tab/: /" >>"$hits"; }

# Reads stream lines; prints those where PAT still matches after the
# placeholder tokens (SED expression $1) are blanked out of the text.
tok_filter() {
    sedx=$1 pat=$2
    while IFS= read -r l; do
        t=${l#*"$tab"}
        r=$(printf '%s\n' "$t" | sed -E "$sedx; $sedx")
        if printf '%s\n' "$r" | grep -Eq "$pat"; then printf '%s\n' "$l"; fi
    done
}
ip_pat='(^|[^0-9.])([0-9]{1,3}\.){3}[0-9]{1,3}($|[^0-9])'
ip_ok='s#(^|[^0-9.])(192\.0\.2|198\.51\.100|203\.0\.113)\.[0-9]{1,3}($|[^0-9])#\1 \3#g'
mac_pat='(^|[^0-9A-Fa-f:-])(([0-9A-Fa-f]{2}:){5}|([0-9A-Fa-f]{2}-){5})[0-9A-Fa-f]{2}($|[^0-9A-Fa-f:-])'
mac_ok='s#(^|[^0-9A-Fa-f:-])(00:00:00:00:00:00|00-00-00-00-00-00)($|[^0-9A-Fa-f:-])#\1 \3#g'

# ipv4 (dependency files excluded, loopback/unspecified lines allowed)
grep -E "$ip_pat" "$stream" |
    grep -vE '^(.*/)?(Cargo\.lock|vendor/)' |
    grep -vE "${tab}(.*[^0-9.])?(0\.0\.0\.0|127\.0\.0\.1)([^0-9.].*)?\$" |
    tok_filter "$ip_ok" "$ip_pat" |
    report ipv4
# /dev/ttyN (digits only) is a virtual terminal, not a UART: blanked first.
tty_pat='/dev/(tty[A-Za-z0-9_]+([^A-Za-z0-9_<${]|$)|serial/by-id)'
grep -E "$tty_pat" "$stream" |
    grep -vE '/dev/ttyRPMSG' |
    tok_filter 's#/dev/tty[0-9]+([^A-Za-z0-9_]|$)# #g' "$tty_pat" |
    report tty
grep -E "$mac_pat" "$stream" |
    tok_filter "$mac_ok" "$mac_pat" |
    report mac
grep -iE 'serial([ _-]?(number|no))?[^A-Za-z0-9@]{0,4}[0-9]{8}($|[^0-9A-Za-z])' "$stream" |
    report serial
grep -iE '(^|[^A-Za-z0-9_])(verdin|colibri|apalis|aquila|smarc)-[a-z0-9]+-[0-9]{8}($|[^A-Za-z0-9_])' "$stream" |
    report hostname
grep -E "$uh_re" "$stream" |
    grep -viE 'co-authored-by:|signed-off-by:|git@github\.com|git@gitlab\.com|noreply' |
    uh_filter |
    report user@host
grep -E -e '-----BEGIN ([A-Z0-9]+ )*PRIVATE KEY' "$stream" | report ssh-key
# Literal values only, so code identifiers, expressions and types never match:
#  (1) key=value, no space round "=", bare value (config, shell, URL query);
#  (2) key = "literal" or 'literal' of 4+ characters, not starting with a
#      placeholder character ($ < {);
#  (3) "password"/"passwd" = bare word at the end of the line (YAML, docs);
#      only a letter or digit before the word hides it, so the environment
#      variable DB_PASSWORD still matches ("_" never hides a keyword).
# "let token = size_of::<T>();", "dc->tokens[i].token = token;" and
# "let mut token = 0xDEAD_BEEF;" have spaces round "=" and no quote: no match.
sq=$(printf '\047')
kw='(password|passwd|token|secret|api_key)'
secret_re="${kw}=[\"${sq}]?[A-Za-z0-9+/_.-]|${kw} *= *[\"${sq}][^\"${sq} \$<{][^\"${sq}]{3,}[\"${sq}]|(^|[^A-Za-z0-9])(password|passwd) += +[A-Za-z0-9+/_.-]+ *\$"
# QEMU/board console log lines of the readiness scenario ("ce: readiness
# case=... token=3 ...") carry the integer ReadyToken counter, not a
# credential. Only "token=<digits>" on such a line is blanked; any other
# credential on the same line is still reported.
ce_log='/^[^A-Za-z0-9]*ce: readiness case=[a-z_]+ /s/ token=[0-9]+([^A-Za-z0-9_]|$)/ \1/g'
# Replaced-drop gate log lines ("replaced_gate route=timeout ... token=harness
# ...") name the token source, not a credential: only "token=harness" there.
rg_log='/(^|[^A-Za-z0-9_])replaced_gate route=/s/ token=harness([^A-Za-z0-9_]|$)/ \1/g'
grep -iE "$secret_re" "$stream" |
    while IFS= read -r l; do
        t=${l#*"$tab"}
        r=$(printf '%s\n' "$t" | sed -E "$ce_log; $ce_log; $rg_log")
        if printf '%s\n' "$r" | grep -iEq "$secret_re"; then printf '%s\n' "$l"; fi
    done |
    report secret

status=0
if [ -s "$hits" ]; then
    status=1
    if [ "$filemode" -eq 1 ]; then
        echo "check-no-board-secrets: possible board secrets in $desc:" >&2
    else
        echo "check-no-board-secrets: possible board secrets added since $desc:" >&2
    fi
    sort -u "$hits" >&2
fi
if [ -s "$errors" ]; then
    echo "check-no-board-secrets: scan incomplete ($desc)" >&2
    exit 3
fi
[ "$status" -eq 0 ] || exit "$status"
echo "check-no-board-secrets: clean ($desc)"
