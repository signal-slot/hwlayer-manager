#!/bin/sh
# Fail if a tracked file contains a farm identifier: board address, host name,
# serial/UART path, ssh target, MAC address or credential.
#
# Usage: scripts/check-no-farm-ids.sh [FILE_OR_DIR...]   (run from anywhere in the repo)
#   no FILE: scan every tracked file (the repo-wide check).
#   FILE_OR_DIR...: a directory is walked recursively and every regular file
#            under it is scanned (binary files are skipped by grep -I, as in
#            check-no-board-secrets.sh); scan only those files (tracked or not, paths relative to the
#            current directory), with the same categories, allowlist,
#            fixture table and 'secrets-ok' marker; the built-in exclusions
#            (this script, Cargo.lock, scripts/testdata/) do not apply to a
#            file named on the command line.
# Exit:  0 clean, 1 matches remain (printed as file:line:text),
#        2 an argument is neither a regular file nor a directory.
#
# A line carrying the marker 'secrets-ok' is skipped, as in
# check-no-board-secrets.sh (use sparingly, on deliberate fixtures).
#
# Allowlist: each ALLOW entry is "extended regex|reason".  Allowed substrings
# are blanked out of a matched line, then the category regex is tested again
# on what is left, so an allowed string never hides another identifier on the
# same line.  Keep each regex narrow and give every entry a reason.
# This script is POSIX sh: it parses with `dash -n` and runs unchanged under
# dash, bash or any POSIX shell (no arrays, no [[, no here-strings, no local).
set -eu

# quote WORD: print WORD as one single-quoted shell word, safe for eval.
quote() { printf "'%s'" "$(printf '%s' "$1" | sed "s/'/'\\\\''/g")"; }

# Resolve FILE arguments before changing directory.  FILES_Q holds them as
# single-quoted words (paths relative to the top level when inside it).
top=$(cd "$(git rev-parse --show-toplevel)" && pwd -P)
FILES_Q=''
nfiles=0
given=0
lst=$(mktemp "${TMPDIR:-/tmp}/nfi-args.XXXXXX") || exit 2
trap 'rm -f "$lst"' EXIT HUP INT TERM
# add_file PATH: resolve one regular file and append it to FILES_Q.
add_file() {
  abs="$(cd "$(dirname "$1")" && pwd -P)/$(basename "$1")"
  case $abs in "$top"/*) abs=${abs#"$top"/} ;; esac
  FILES_Q="$FILES_Q $(quote "$abs")"
  nfiles=$((nfiles + 1))
}
for a in "$@"; do
  given=1
  if [ -d "$a" ]; then
    # A directory is walked recursively, every regular file under it, sorted
    # (as check-no-board-secrets.sh does); an empty directory adds nothing.
    find "$a" -type f | LC_ALL=C sort >"$lst"
    while IFS= read -r f; do add_file "$f"; done <"$lst"
  elif [ -f "$a" ]; then
    add_file "$a"
  else
    echo "check-no-farm-ids: no such file or directory: $a" >&2; exit 2
  fi
done
# Arguments were given but named no file (empty directories): nothing to scan,
# not a repo-wide scan.
if [ "$given" -eq 1 ] && [ "$nfiles" -eq 0 ]; then
  echo "check-no-farm-ids: clean"; exit 0
fi
cd "$top"

SQ="'"
IPV4='(^|[^0-9.])([0-9]{1,3}\.){3}[0-9]{1,3}($|[^0-9])'
TSNET='[A-Za-z0-9-]+\.ts\.net'
# A name directly followed by <, $ or { (/dev/ttyUSB<n>, /dev/ttyACM$N) is a placeholder.
SERIAL='/dev/(ttyUSB|ttyACM)([0-9]+|[^0-9<${]|$)|/dev/serial/by-(id|path)/'
# The first alternative is an ssh command line: 'ssh', then real ssh
# arguments (options like -p 22 or -i key.pem, ports), then the login at the
# target.  A middle word that ends in sentence punctuation
# ('targets;', 'targets:') marks prose
# naming shapes, not a command line, so "not ssh targets; real user@host
# targets" is not a target.  A login directly after 'ssh ', and a bare login
# at a dotted host anywhere (second alternative), are unchanged.
MID='[^[:space:]@]*[^[:space:]@;,:!?]'
SSHTGT='ssh[[:space:]]+('"$MID"'[[:space:]]+)*[a-z_][a-z0-9_-]*@[A-Za-z0-9]|(^|[^A-Za-z0-9_.@/-])[a-z_][a-z0-9_-]*@[A-Za-z0-9][A-Za-z0-9.-]*\.[A-Za-z]{2,}'
MAC='(^|[^0-9A-Fa-f:])([0-9A-Fa-f]{2}:){5}[0-9A-Fa-f]{2}($|[^0-9A-Fa-f:])'
# A credential is a name followed by a literal value.  password/passwd: any
# opaque unquoted word or a quoted string.  token: a quoted string of 3+
# characters, or an unquoted opaque literal mixing letters and digits
# (abc123secret), JWT-like (a.b.c) or base64-like (+ /) value, not followed by
# ( : < (a call, path or prose).
# Identifiers, types, calls, 0x.. numbers and prose after "token:" are not
# credentials.  An unquoted all-letter token value is not caught (accepted).
CREDVAL='([A-Za-z][A-Za-z_-]*[0-9]|[1-9][0-9]*[A-Za-z_-]|[A-Za-z][A-Za-z_-]*[+/])[A-Za-z0-9_+/.-]*($|[^A-Za-z0-9_+/.(:<-])'
CRED='(password|passwd)[[:space:]]*[=:][[:space:]]*["'"$SQ"']?[^[:space:]"'"$SQ"'$<{(]{3,}|token[[:space:]]*[=:][[:space:]]*(Some\(["'"$SQ"'][^[:space:]"'"$SQ"']{3,}["'"$SQ"']\)|0[xX][0-9A-Fa-f]{12,}|["'"$SQ"'][^[:space:]"'"$SQ"'][^"'"$SQ"']{2,}["'"$SQ"']|'"$CREDVAL"')'

# Allowlist (regex|reason).  The reason is everything after the last '|'.
# One entry per line; the wrapping single quotes are part of the entry text
# and are stripped again when the entries are read.
ALLOW=$(cat <<'ALLOW_ENTRIES_EOF'
  '(^|[^0-9.])(127\.0\.0\.1|0\.0\.0\.0)($|[^0-9])|loopback / unspecified address, not a farm host'
  '(^|[^0-9.])(192\.0\.2|198\.51\.100|203\.0\.113)\.[0-9]+|RFC 5737 documentation ranges'
  '(^|[^0-9.])(6\.6\.157|12\.0\.4|7\.8\.0)($|[^0-9.])|board kernel / Weston / BSP versions that look like IPs'
  'tty(USB|ACM|S)?(X|<[A-Za-z_]+>|\$\{?[A-Za-z_]+\}?)|UART placeholder token: ttyX, ttyUSBX, ttyUSB<n>, ttyACM$N; a tty name carrying digits is a real device and stays flagged'
  '@(example\.(com|org|net|invalid)|users\.noreply\.github\.com)|documentation, .invalid or noreply addresses'
  'noreply@anthropic\.com|commit trailer address (Co-Authored-By), not a farm host'
  'modprobe@drm\.service|systemd unit instance name in a quoted boot log, not a mail or ssh target'
  '[A-Za-z0-9_-]+@[A-Za-z0-9_:-]+\.(service|socket|target|timer)\.?([^A-Za-z0-9_.]|$)|systemd unit instance (getty@tty1.service), not an ssh or mail target; a dotted host such as user@host.example.org stays flagged'
  '@lists\.freedesktop\.org|public upstream mailing-list address in kernel patch-series URLs'
  'agl-dev-community@lists\.automotivelinux\.org|public AGL upstream mailing-list address'
  'git@(github|gitlab)\.com|public git remote user, not a farm host'
  'tty(USB|ACM)(<[A-Za-z_]+>|\$\{?[A-Za-z_]+\}?)|UART placeholder (ttyUSB<n>, ttyACM$N), as in check-no-board-secrets.sh'
  '(password|passwd|token)[[:space:]]*:[[:space:]]*&[[:space:]]*(mut[[:space:]]+)?[A-Za-z_]+|Rust parameter or field typed as a reference, not a credential value'
  '(password|passwd|token)[[:space:]]*[=:][[:space:]]*.?(none|null|true|false|xxx+|redacted|changeme)|placeholder value'
  '(serial-)?getty@tty[0-9]+(\.service)?|systemd getty instance unit name (getty@tty1.service), not an ssh target'
  'token[[:space:]]*:[[:space:]]*ReadyToken([^A-Za-z0-9_]|$)|Rust parameter or field of the readiness type ReadyToken, not a credential'
  '[A-Za-z0-9_]*token[[:space:]]*:[[:space:]]*(Option|Result|Box|Arc|Rc|Vec|VecDeque|BTreeMap|HashMap)<|Rust field or parameter typed as a standard library generic (token: Option<OwnedFd>), not a credential; a value starting with these type names is a type, not a secret'
  'ReadyToken[[:space:]]*=[[:space:]]*ReadyToken\(|Rust const of type ReadyToken, not a credential'
  'had_token[[:space:]]*=[[:space:]]*self\.|Rust bool local computed from self, not a credential'
  '[A-Za-z0-9_]*token[[:space:]]*:[[:space:]]*(\*(mut|const)[[:space:]]+)?[ui](8|16|32|64|128|size)([^A-Za-z0-9_]|$)|Rust field, parameter or binding typed as an integer (token: u64, next_token: u64), not a credential'
  '[A-Za-z0-9_]*token[[:space:]]*=[[:space:]]*ReadyToken\(|let binding whose value is a ReadyToken(...) constructor, not a credential'
  '[A-Za-z0-9_]*token::[A-Za-z_]+|Rust path separator after an identifier ending in token (ReadyToken::default), not a credential'
  '[A-Za-z0-9_]*token[[:space:]]*=[[:space:]]*[0-9][0-9_]*[ui](8|16|32|64|128|size)([^A-Za-z0-9_]|$)|Rust integer literal with a type suffix (next_token = 100u64), not a credential'
  'let[[:space:]]+(mut[[:space:]]+)?[A-Za-z0-9_]*token[[:space:]]*=[[:space:]]*(\|[^|]*\||[A-Za-z_][A-Za-z0-9_]*(\.[A-Za-z_][A-Za-z0-9_]*(\(\))?)*\.[A-Za-z_][A-Za-z0-9_]*\()|Rust let binding of a closure or a method-call expression, not a credential'
  '[A-Za-z0-9_>.]+token[[:space:]]*=[[:space:]]*([0-9]{1,6}|token)[[:space:]]*;|Rust or C assignment to a prefixed or field-access token name of a short number or of token (dc.refuse_token = 14; x.token = token;), not a credential'
  '\*token[[:space:]]*=[[:space:]]*[A-Za-z_]+\.|Rust deref assignment of an expression (*token = state.token().0), not a credential'
  '[A-Za-z0-9_]*token[[:space:]]*:[[:space:]]*(Option|Box|Arc|Rc|Vec)<[A-Za-z0-9_:<>]+>|Rust field or parameter typed Option<T> or another generic wrapper, not a credential'
  '[A-Za-z0-9_.]*token[[:space:]]*=[[:space:]]*Some\([A-Za-z_][A-Za-z0-9_]*\)[[:space:]]*;|Rust assignment of Some(identifier) to a token field, not a credential'
  '[a-z_-]+@tty[0-9]+\.service|systemd getty unit instance name in a quoted boot log, not an ssh or mail target'
  '(no|a|the|third|engine|another|same) token[[:space:]]*:[[:space:]]+[A-Za-z][A-Za-z0-9]{0,9}[[:space:]"*,)]|English prose naming a readiness token followed by a short word, not a credential'
  '(^|[^A-Za-z0-9_])token[[:space:]]*:[[:space:]]*Option<|Rust field or parameter typed Option<...>, not a credential'
  '(^|[^A-Za-z0-9_])token[[:space:]]*=[[:space:]]*Some\([a-z_][a-z0-9_]*\)[[:space:]]*;|Rust assignment of Some(identifier); to a token field (slot.token = Some(duplicate);), not a credential; a literal inside Some(...) still fails'
  'let[[:space:]]+token[[:space:]]*=[[:space:]]*size_of::<|quoted non-secret example in check-no-board-secrets docs (let token = size_of::<T>();)'
  'let[[:space:]]+mut[[:space:]]+token[[:space:]]*=[[:space:]]*0xDEAD_BEEF;|quoted non-secret example in check-no-board-secrets docs (let mut token = 0xDEAD_BEEF;)'
  '(^|[^A-Za-z0-9_.@/-])user@host($|[^A-Za-z0-9_.-])|documentation placeholder login user@host with no domain (prose naming ssh target shapes), not a target; a dotted host such as user@host.example.org stays flagged'
  '(^|[^A-Za-z0-9_.-])board\.ts\.net($|[^A-Za-z0-9_.-])|literal placeholder name board.ts.net in a lint test fixture; any other tailnet name, also host.board.ts.net, stays flagged'
ALLOW_ENTRIES_EOF
)

# Fixture allowlist (path|fixed text|reason): a line of exactly this file that
# contains this fixed string is accepted.  These are the sample values that
# secret-scan tests and comments must contain on purpose.  Matching is per
# file AND per string, so the same text anywhere else is still reported.
FIXTURES=$(cat <<'FIXTURES_ENTRIES_EOF'
  'crates/composition-drm/src/fence.rs|token: Option<OwnedFd>,|Rust struct field holding a fence fd, not a credential'
  'crates/composition-drm/src/fence.rs|slot.token = Some(duplicate);|Rust assignment of a duplicated fd, not a credential'
  'scripts/redact-board-log.test.sh|check userhost-eol |redaction test fixture with a made-up login alice@myboard, not a farm target'
  'scripts/check-no-board-secrets-README.md|dc->tokens[i].token = token;|README example of C code the secret scan must not flag'
  'scripts/check-no-board-secrets.sh|dc->tokens[i].token = token;|comment example of C code the secret scan must not flag'
  'scripts/check-no-board-secrets.sh|1.2.3.4|comment: example dependency version that looks like an IPv4 address'
  'scripts/check-no-board-secrets.test.sh|1.2.3.4|fixture: dependency version in Cargo.lock/vendor must not be flagged'
  'scripts/check-no-board-secrets.sh|/dev/ttyUSB0|FIXTURES table entry that names the serial sample to allow'
  'scripts/check-no-board-secrets.sh|aa:bb:cc:dd:ee:ff|FIXTURES table entry that names the MAC sample to allow'
  'scripts/check-no-board-secrets.sh|let token = abc123|FIXTURES table entry that names the credential sample to allow'
  'scripts/check-no-board-secrets.sh|Password=x|FIXTURES table entry that names the credential sample to allow'
  'scripts/check-no-board-secrets.sh|let token = size_of::<T>();|comment quoting a Rust line the secrets lint must not flag'
  'scripts/check-no-board-secrets.sh|let mut token = 0xDEAD_BEEF;|comment quoting a Rust line the secrets lint must not flag'
  'scripts/check-no-board-secrets-README.md|let token = size_of::<T>();|README quoting Rust and C lines the secrets lint must not flag'
  'scripts/check-no-board-secrets-README.md|let mut token = 0xDEAD_BEEF;|README quoting Rust and C lines the secrets lint must not flag'
  'scripts/check-sow-risks.test.sh|board at 192.168.1.20|fixture: fake board address the risks check must reject'
  'scripts/check-zephyr-apps.test.sh|192.168.1.5|fixture: private-range sample the Zephyr-app check must reject'
  'scripts/check-zephyr-apps.test.sh|/dev/ttyUSB0|fixture: serial path the Zephyr-app check must reject'
  'scripts/check-sow-risks.test.sh|192.168.1.20|fixture: private-range sample the SoW-risks check must reject'
  'scripts/check-no-farm-ids.test.sh|ip="10.1.2.3"|fixture: fake IPv4 this check must reject'
  'scripts/check-no-farm-ids.test.sh|1.2.3.4|fixture: lockfile version that must not be flagged'
  'scripts/check-no-farm-ids.test.sh|let token = abc123;|fixture: token assignment this check must reject'
  'scripts/check-m2-acceptance.test.sh|board at 10.20.30.40|fixture: fake board address the c7 check must reject'
  'scripts/check-m2-acceptance.test.sh|/dev/ttyUSB0|fixture: serial path the c7 check must reject'
  'scripts/check-no-board-secrets.test.sh|10.1.2.3Hz|fixture: fake IPv4 with a Hz suffix the secrets check must reject'
  'scripts/check-no-board-secrets.test.sh|linux-kernel@vger.kernel.org|fixture: public kernel mailing-list address'
  'scripts/board-run-bundle.test.sh|10.9.8.7|fixture: fake board address the bundle scrubber must remove'
  'scripts/board-run-bundle.test.sh|aa:bb:cc:dd:ee:ff|fixture: fake MAC the bundle scrubber must remove'
  'scripts/testdata/board-run-bundle/fake-cmd.sh|10.9.8.7|fixture: fake board address the bundle scrubber must remove'
  'scripts/testdata/board-run-bundle/fake-cmd.sh|/dev/ttyUSB3|fixture: fake UART path the bundle scrubber must remove'
  'scripts/testdata/board-run-bundle/fake-cmd.sh|aa:bb:cc:dd:ee:ff|fixture: fake MAC the bundle scrubber must remove'
  'scripts/scrub-kms-dump-README.md|`/dev/serial/by-id/*`|README table row naming the pattern the scrubber replaces'
  'scripts/testdata/scrub-kms-dump/input.txt|/dev/ttyUSB7|fixture: fake UART path the KMS-dump scrubber must remove'
  'scripts/testdata/scrub-kms-dump/input.txt|02:00:5e:10:00:01|fixture: fake MAC the KMS-dump scrubber must remove'
  'scripts/testdata/scrub-kms-dump/input.txt|password=hunter2|fixture: fake credential the KMS-dump scrubber must remove'
  'scripts/check-m2-acceptance.test.sh|10.20.30.40|fixture: fake address the M2 acceptance check must reject'
  'scripts/check-m2-acceptance.test.sh|/dev/ttyUSB0|fixture: fake UART path the M2 acceptance check must reject'
  'scripts/check-no-farm-ids.test.sh|let token = abc123|fixture: credential sample that must stay flagged'
  'crates/composition-drm/tests/common/recorded.rs|parse_format(token: &str)|Rust parameter named token, not a credential'
  'crates/composition-core/src/engine.rs|/// token: unregistered, writable,|doc comment listing readiness-token states, not a credential'
  'crates/composition-fake/tests/sow7_unready_scanout.rs|next_token: u64,|Rust struct field (token counter), not a credential'
  'crates/composition-fake/tests/sow7_unready_scanout.rs|let token = ReadyToken(7);|Rust readiness token value, not a credential'
  'docs/fences/ffi-abi-design.md|0 means "no token: complete"|prose in a C comment describing the readiness token, not a credential'
  'scripts/check-sow-risks.test.sh|board at 192.168.1.20 here|fixture: fake board address the R-01 check must reject'
  'scripts/check-sow-risks.test.sh|board at 192.168.1.20\n|fixture: fake board address appended to a report the R-01 check must reject'
  'scripts/metrics-page-skeleton.test.sh|host=10.1.2.3|fixture: fake host address the metrics page must not carry'
  'scripts/redact-board-log.test.sh|5.6.7.8.|fixture: fake IPv4 the board-log redactor must replace'
  'scripts/redact-board-log.test.sh|/dev/ttyUSB0|fixture: fake UART path the board-log redactor must replace'
  'scripts/redact-board-log.test.sh|aa:bb:cc:dd:ee:ff|fixture: fake MAC the board-log redactor must replace'
  'scripts/redact-board-log.sh|# /dev/serial/by-id/* -> <tty>|comment naming the pattern the redactor replaces'
  'scripts/redact-board-log.sh|s#/dev/serial/by-id/[^|sed pattern the redactor uses to replace UART paths'
  'scripts/check-no-board-secrets.sh|/dev/ttyS devices|allowlist entry naming the ttyS device family in an old commit message'
  'scripts/check-no-board-secrets.sh|00:00:00:00:00:00|all-zero MAC the secrets check deliberately allows (comment and sed pattern)'
  'crates/composition-fake/tests/readiness_buffer_reuse.rs|with a new token: the old|English prose in a test comment, not a credential'
  'crates/composition-ffi-staticlib/tests/c/fence_edges.c|uint64_t token = 55;|C test local holding a readiness token id, not a credential'
  'crates/composition-ffi-staticlib/tests/c/fence_events.c|A signalled token: submission id|English prose in a C test comment, not a credential'
  'crates/composition-ffi-staticlib/tests/c/fence_events.c|A failed token: DROPPED|English prose in a C test comment, not a credential'
  'scripts/board-run-bundle-scenarios.test.sh|10.9.8.7|fixture: fake board address the bundle scrubber must remove'
  'scripts/board-run-bundle-scenarios.test.sh|aa:bb:cc:dd:ee:ff|fixture: fake MAC the bundle scrubber must remove'
  'scripts/liftoff-report-lint-README.md|`6.6.23.1`|README example of a four-part version the lint flags'
  'crates/composition-core/tests/readiness_footprint.rs|let token = size_of::<ReadyToken>();|size of the readiness type, not a credential'
  'crates/composition-core/tests/readiness_random.rs|// Time-out is per token: once|English prose in a test comment, not a credential'
  'crates/composition-drm/tests/no_fence_baseline.rs|no readiness token: nothing is requested|English prose in a test comment, not a credential'
  'crates/composition-fake/tests/readiness_fallback.rs|A failed or timed-out token: the|English prose in a doc comment, not a credential'
  'crates/composition-ffi/tests/readiness.rs|let mut token = 0xDEAD_BEEF;|out-parameter poison value in a test, not a credential'
  'crates/composition-ffi/tests/readiness.rs|let mut token = 0xDEAD_BEEF_u64;|out-parameter poison value in a test, not a credential'
  'crates/composition-ffi/tests/readiness.rs|share one token: one signal|English prose in a doc comment, not a credential'
  'crates/composition-ffi/tests/readiness.rs|/// A failed token: the buffer|English prose in a doc comment, not a credential'
  'scripts/check-no-board-secrets-README.md|`let token = size_of::<T>();`|README example of code the secrets check must not flag'
  'scripts/check-no-board-secrets-README.md|`dc->tokens[i].token = token;`|README example of code the secrets check must not flag'
  'scripts/check-no-board-secrets.sh|"let token = size_of::<T>();"|comment example of code the secrets check must not flag'
  'scripts/check-no-board-secrets.sh|"let mut token = 0xDEAD_BEEF;"|comment example of code the secrets check must not flag'
  'scripts/check-no-board-secrets.sh|Blanked before the check: "token = NAME("|comment describing the allow pattern, not a credential'
  'scripts/check-no-board-secrets.sh|let token = size_of::<T>()|comment quoting a non-secret Rust binding example, not a credential'
  'scripts/check-no-board-secrets.sh|dc->tokens[i].token = token;|comment quoting a non-secret C assignment example, not a credential'
  'scripts/check-no-board-secrets.sh|let mut token = 0xDEAD_BEEF|comment quoting a non-secret poison value example, not a credential'
  'scripts/check-no-board-secrets-README.md|let token = size_of::<T>()|README example of a non-secret Rust binding'
  'scripts/redact-board-log.test.sh|check userhost-eol |redaction test fixture with a made-up login alice@myboard, not a farm target'
  'scripts/check-no-board-secrets-README.md|dc->tokens[i].token = token;|README example of a non-secret C assignment'
  'scripts/check-no-board-secrets-README.md|let mut token = 0xDEAD_BEEF|README example of a non-secret token value'
FIXTURES_ENTRIES_EOF
)

# Never scanned: this script (holds the patterns), the lockfile, and
# scripts/testdata/ (deliberately fake IPs, MACs, UART paths and credentials
# for the scrubber self-tests; the only directory exclusion, patterns are
# unchanged).
EXCL1=':(exclude)scripts/check-no-farm-ids.sh'
EXCL2=':(exclude)Cargo.lock'
EXCL3=':(exclude)scripts/testdata'

# entries TEXT: print the entries of an ALLOW or FIXTURES table, one per line,
# without the indent and the wrapping single quotes.
entries() {
  printf '%s\n' "$1" | sed -e 's/^[[:space:]]*//' -e '/^$/d' -e "s/^'//" -e "s/'\$//"
}
ALLOW_LIST=$(entries "$ALLOW")
FIXTURES_LIST=$(entries "$FIXTURES")

# Join the allowlist regexes (everything before the last '|') into one
# alternation.
allow_re=''
while IFS= read -r e; do
  allow_re="$allow_re${allow_re:+|}(${e%|*})"
done <<ALLOW_BUILD_EOF
$ALLOW_LIST
ALLOW_BUILD_EOF

# A /dev/ttyS<digits> console device is a real UART (like ttyUSB0 or ttyACM1).
# ttyS<N>, ttyS$N and ttySX name a slot, not a device, so they are allowed.
TTYS='/dev/ttyS([0-9]+|[^0-9<${X]|$)'

fail=0
scan() { # name regex [grep flags]  (the regex is passed as -e REGEX)
  name=$1 re=$2
  shift 2
  set -- "$@" -e "$re"
  if [ "$nfiles" -gt 0 ]; then
    out=$(eval "grep -nIHE \"\$@\" -- $FILES_Q" || true)
  else
    out=$(git grep -nIE "$@" -- . "$EXCL1" "$EXCL2" "$EXCL3" || true)
  fi
  if [ -n "$out" ]; then
    out=$(printf '%s\n' "$out" | while IFS= read -r l; do
            t=${l#*:}; t=${t#*:}
            f=${l%%:*}
            # same marker check-no-board-secrets.sh honours
            case $t in *secrets-ok*) continue ;; esac
            fx_hit=0
            while IFS= read -r fx; do
              fxf=${fx%%|*}
              [ "$f" = "$fxf" ] || continue
              fxt=${fx#*|}; fxt=${fxt%%|*}
              case $t in *"$fxt"*) fx_hit=1; break ;; esac
            done <<FIXTURES_CHECK_EOF
$FIXTURES_LIST
FIXTURES_CHECK_EOF
            [ "$fx_hit" -eq 0 ] || continue
            # blank allowed substrings (twice: a match consumes its boundary
            # character), then re-test the category on what is left
            t=$(printf '%s\n' "$t" | sed -E "s/$allow_re/ /gI; s/$allow_re/ /gI")
            if printf '%s\n' "$t" | grep -qE "$@"; then printf '%s\n' "$l"; fi
          done)
  fi
  [ -n "$out" ] || return 0
  printf '== %s ==\n%s\n' "$name" "$out"
  fail=1
}

scan 'IPv4 address'         "$IPV4"
scan '.ts.net name'         "$TSNET" -i
scan 'serial/UART path'     "$SERIAL" -e "$TTYS"
scan 'user@host ssh target' "$SSHTGT"
scan 'MAC address'          "$MAC"
scan 'credential'           "$CRED" -i

[ "$fail" -eq 0 ] && echo "check-no-farm-ids: clean"
exit "$fail"
