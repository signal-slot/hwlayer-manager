#!/bin/sh
# kvm-snapshot.test.sh - mocked tests for kvm-snapshot.sh (no device, no network).
# Run: sh scripts/kvm-snapshot.test.sh
here=$(cd "$(dirname "$0")" && pwd)
root=$TMPDIR
[ -n "$root" ] || root=.
T=$(mktemp -d "$root/kvm-snap-test.XXXXXX") || exit 1
trap 'rm -rf "$T"' EXIT
mkdir "$T/bin"
fail=0
ok() { echo "ok   $1"; }
bad() { echo "FAIL $1"; fail=1; }

# Mock curl: reads the config on stdin, logs it, answers by MOCK_MODE.
cat >"$T/bin/curl" <<'MOCK'
#!/bin/sh
cfg=$(cat)
printf '%s\n--\n' "$cfg" >>"$MOCK_LOG"
case $cfg in
*api/auth/login*) printf '{"code":0,"data":{"token":"TOK123"}}'; exit 0 ;;
esac
case $MOCK_MODE in
ok) printf '\377\330JPEGDATA\377\331' ;;
mjpeg) printf -- '--frame\r\nContent-Type: image/jpeg\r\n\r\n\377\330FIRST\377\331\r\n--frame\r\n\r\n\377\330SECOND\377\331\r\n' ;;
http) exit 22 ;;
html) printf '<html>hello</html>' ;;
timeout) exit 28 ;;
needcookie)
    case $cfg in
    *'Cookie: nano-kvm-token'*TOK123*) printf '\377\330X\377\331' ;;
    *) exit 22 ;;
    esac
    ;;
esac
exit 0
MOCK
chmod +x "$T/bin/curl"
export PATH="$T/bin:$PATH" TMPDIR="$T" MOCK_LOG="$T/log"
unset HWL_KVM_TOKEN HWL_KVM_USER HWL_KVM_PASSWORD HWL_KVM_TIMEOUT HWL_KVM_INSECURE
export HWL_KVM_URL=http://kvm.invalid

run() { # name mode expected_rc [args...]
    name=$1; mode=$2; want=$3; shift 3
    rm -f "$T/out.jpg"; : >"$T/log"
    MOCK_MODE=$mode sh "$here/kvm-snapshot.sh" "$@" >"$T/stdout" 2>"$T/stderr"
    rc=$?
    if [ "$rc" = "$want" ]; then ok "$name rc=$rc"; else bad "$name: rc $rc want $want"; fi
    [ "$(wc -l <"$T/stderr")" -le 1 ] || bad "$name: stderr is more than one line"
}
magic() { [ "$(od -An -tx1 -N2 "$1" | tr -d ' \n')" = ffd8 ]; }

run success ok 0 "$T/out.jpg"
if magic "$T/out.jpg" && [ "$(wc -c <"$T/out.jpg")" -eq 12 ]; then ok "success frame bytes"; else bad "success frame bytes"; fi
if grep -q 'http://kvm.invalid/api/stream/mjpeg' "$T/log"; then ok "stream endpoint used"; else bad "stream endpoint"; fi

run mjpeg-first-frame mjpeg 0 "$T/out.jpg"
if magic "$T/out.jpg" && grep -q FIRST "$T/out.jpg" && ! grep -q SECOND "$T/out.jpg" &&
    [ "$(wc -c <"$T/out.jpg")" -eq 9 ]; then ok "first frame only"; else bad "first frame only"; fi

( unset HWL_KVM_URL; run missing-url ok 2 "$T/out.jpg"; exit $fail ) || fail=1
( unset HWL_KVM_URL; MOCK_MODE=ok sh "$here/kvm-snapshot.sh" "$T/out.jpg" 2>&1 | grep -q HWL_KVM_URL ) &&
    ok "missing-url names variable" || bad "missing-url message"
[ ! -e "$T/out.jpg" ] && ok "no output on error" || bad "output left on error"
( HWL_KVM_USER=u; export HWL_KVM_USER; run user-without-password ok 2 "$T/out.jpg"; exit $fail ) || fail=1
run no-args ok 2
run http-error http 3 "$T/out.jpg"
run timeout timeout 4 -t 1 "$T/out.jpg"
run non-jpeg html 5 "$T/out.jpg"
[ ! -e "$T/out.jpg" ] && ok "non-jpeg leaves no file" || bad "non-jpeg left file"
run bad-timeout ok 2 -t abc "$T/out.jpg"

# Login flow (needs openssl for the password encryption).
if command -v openssl >/dev/null 2>&1; then
    pw=somepass
    ( HWL_KVM_USER=someuser; HWL_KVM_PASSWORD=$pw; export HWL_KVM_USER HWL_KVM_PASSWORD
      run login needcookie 0 "$T/out.jpg"
      if grep -q 'Cookie: nano-kvm-token.*TOK123' "$T/log"; then ok "login token sent as cookie"; else bad "cookie"; fi
      if ! grep -q somepass "$T/log"; then ok "password not sent in clear"; else bad "clear password"; fi
      exit $fail ) || fail=1
else
    echo "skip login (no openssl)"
fi
tk=TOK123
( HWL_KVM_TOKEN=$tk; export HWL_KVM_TOKEN
  run token-env needcookie 0 "$T/out.jpg"
  if ! grep -q login "$T/log"; then ok "token skips login"; else bad "token login"; fi
  run leak http 3 "$T/out.jpg"
  if ! grep -q -e kvm.invalid -e TOK123 "$T/stdout" "$T/stderr"; then ok "no address/token printed"; else bad "leak"; fi
  exit $fail ) || fail=1

# Syntax.
if sh -n "$here/kvm-snapshot.sh"; then ok "sh -n"; else bad "sh -n"; fi
if command -v dash >/dev/null 2>&1; then
    if dash -n "$here/kvm-snapshot.sh"; then ok "dash -n"; else bad "dash -n"; fi
fi
exit $fail
