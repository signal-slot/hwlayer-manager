#!/bin/sh
# kvm-snapshot.sh - save one JPEG still frame from a NanoKVM into OUT.jpg.
# Usage: sh scripts/kvm-snapshot.sh [-t SECONDS] OUT.jpg
# See scripts/kvm-snapshot-README.md. Address and login come only from the
# environment; nothing is printed or written beyond OUT.jpg.
#   HWL_KVM_URL       base URL of the KVM web interface (required)
#   HWL_KVM_TOKEN     existing nano-kvm-token value (optional; skips login)
#   HWL_KVM_USER, HWL_KVM_PASSWORD   login (optional; both or neither)
#   HWL_KVM_TIMEOUT   seconds per request (default 10)
#   HWL_KVM_INSECURE  1 = curl -k (self-signed https)
# Exit: 0 ok, 2 usage/missing variable, 3 HTTP error, 4 timeout,
#       5 not a JPEG / truncated, 6 other curl or login failure.

usage() {
    echo "kvm-snapshot: usage: kvm-snapshot.sh [-t SECONDS] OUT.jpg" >&2
    exit 2
}

timeout=${HWL_KVM_TIMEOUT:-10}
while getopts t: o; do
    case $o in
    t) timeout=$OPTARG ;;
    *) usage ;;
    esac
done
shift $((OPTIND - 1))
[ $# -eq 1 ] || usage
out=$1
case $timeout in
'' | *[!0-9]* | 0)
    echo "kvm-snapshot: timeout must be a positive integer" >&2
    exit 2
    ;;
esac
[ -n "$HWL_KVM_URL" ] || { echo "kvm-snapshot: HWL_KVM_URL is not set" >&2; exit 2; }
if [ -n "$HWL_KVM_USER$HWL_KVM_PASSWORD" ] &&
    { [ -z "$HWL_KVM_USER" ] || [ -z "$HWL_KVM_PASSWORD" ]; }; then
    echo "kvm-snapshot: HWL_KVM_USER and HWL_KVM_PASSWORD must be set together" >&2
    exit 2
fi
case $HWL_KVM_URL in
*\"* | *\\*)
    echo "kvm-snapshot: HWL_KVM_URL has invalid characters" >&2
    exit 2
    ;;
esac
base=${HWL_KVM_URL%/}
insecure=
[ "$HWL_KVM_INSECURE" = 1 ] && insecure=-k

tmproot=$TMPDIR
[ -n "$tmproot" ] || tmproot=$(dirname "$out")
work=$(mktemp -d "$tmproot/kvm-snapshot.XXXXXX") || { echo "kvm-snapshot: cannot make temp dir" >&2; exit 6; }
trap 'rm -rf "$work"' EXIT HUP INT TERM

# The URL and every secret reach curl as a config on stdin, so none of them
# appears in argv. curl's own stderr is dropped (it can echo the host).
pct() {
    sed -e 's/%/%25/g' -e 's/+/%2B/g' -e 's|/|%2F|g' -e 's/=/%3D/g' \
        -e 's/@/%40/g' -e 's/:/%3A/g' -e 's/ /%20/g' -e 's/&/%26/g' \
        -e 's/?/%3F/g' -e 's/#/%23/g'
}

token=$HWL_KVM_TOKEN
if [ -z "$token" ] && [ -n "$HWL_KVM_USER" ]; then
    command -v openssl >/dev/null 2>&1 || { echo "kvm-snapshot: openssl is needed for login" >&2; exit 6; }
    # Same encryption as the web UI: AES-256-CBC via openssl passphrase mode.
    enc=$(printf '%s' "$HWL_KVM_PASSWORD" |
        openssl enc -aes-256-cbc -a -A -salt -md md5 -pass pass:nanokvm-sipeed-2024 2>/dev/null | pct)
    u=$(printf '%s' "$HWL_KVM_USER" | pct)
    [ -n "$enc" ] || { echo "kvm-snapshot: password encryption failed" >&2; exit 6; }
    printf '%s\n' "url = \"$base/api/auth/login\"" \
        'header = "Content-Type: application/json"' \
        "data = \"{\\\"username\\\":\\\"$u\\\",\\\"password\\\":\\\"$enc\\\"}\"" |
        curl -s -f $insecure --max-time "$timeout" -K - >"$work/login" 2>/dev/null
    rc=$?
    case $rc in
    0) ;;
    22) echo "kvm-snapshot: login HTTP error" >&2; exit 3 ;;
    28) echo "kvm-snapshot: login timed out after ${timeout}s" >&2; exit 4 ;;
    *) echo "kvm-snapshot: login failed (curl exit $rc)" >&2; exit 6 ;;
    esac
    token=$(tr -d '\n' <"$work/login" | sed -n 's/.*"token"[ ]*:[ ]*"\([^"]*\)".*/\1/p')
    [ -n "$token" ] || { echo "kvm-snapshot: login returned no token" >&2; exit 6; }
fi

# Read at most 2 MB of the MJPEG stream; curl then ends on SIGPIPE.
{
    {
        printf '%s\n' "url = \"$base/api/stream/mjpeg\""
        [ -n "$token" ] && printf '%s\n' "header = \"Cookie: nano-kvm-token=$token\""
    } | curl -s -f -N $insecure --max-time "$timeout" -K - 2>/dev/null
    echo $? >"$work/rc"
} | head -c 2097152 >"$work/raw"
rc=$(cat "$work/rc" 2>/dev/null || echo 6)
if [ "$rc" = 22 ]; then
    echo "kvm-snapshot: HTTP error from stream endpoint" >&2
    exit 3
fi

# First FF D8 .. FF D9 in the body (byte-aligned matches only).
range=$(od -An -v -tx1 "$work/raw" | tr -d ' \n' | awk '
{ h = $0 }
END {
  pos = 1; s = 0
  while ((i = index(substr(h, pos), "ffd8")) > 0) {
    a = pos + i - 1
    if (a % 2 == 1) { s = a; break }
    pos = a + 1
  }
  if (!s) { print "none"; exit }
  pos = s + 4; e = 0
  while ((i = index(substr(h, pos), "ffd9")) > 0) {
    a = pos + i - 1
    if (a % 2 == 1) { e = a; break }
    pos = a + 1
  }
  if (!e) { print "trunc"; exit }
  st = (s - 1) / 2
  print st, (e - 1) / 2 + 2 - st
}')
case $range in
none)
    if [ "$rc" = 28 ]; then
        echo "kvm-snapshot: timed out after ${timeout}s with no frame" >&2
        exit 4
    fi
    if [ "$rc" != 0 ] && [ "$rc" != 23 ]; then
        echo "kvm-snapshot: curl failed (exit $rc)" >&2
        exit 6
    fi
    echo "kvm-snapshot: response is not a JPEG" >&2
    exit 5
    ;;
trunc)
    if [ "$rc" = 28 ]; then
        echo "kvm-snapshot: timed out after ${timeout}s mid-frame" >&2
        exit 4
    fi
    echo "kvm-snapshot: JPEG frame is truncated" >&2
    exit 5
    ;;
esac
start=${range% *}
len=${range#* }
tail -c +$((start + 1)) "$work/raw" | head -c "$len" >"$work/frame"
mv -f "$work/frame" "$out" || { echo "kvm-snapshot: cannot write output" >&2; exit 6; }
echo "kvm-snapshot: wrote $len bytes"
exit 0
