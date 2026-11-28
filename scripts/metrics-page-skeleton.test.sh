#!/bin/sh
# Self-test for metrics-page-skeleton.sh. All inputs are synthetic.
D=$(dirname "$0")
S=$D/metrics-page-skeleton.sh
T=$TMPDIR/mps.$$
[ -n "$TMPDIR" ] || T=/var/tmp/mps.$$
mkdir -p "$T" && trap 'rm -rf "$T"' EXIT
fail=0
ck() { if ! eval "$2"; then echo "FAIL: $1"; fail=1; fi; }

cat > "$T/info" <<'X'
kernel=0.0-synthetic
driver=fakedrv
mode=800x600
refresh_hz=60
unknown line here
host=10.1.2.3
X
cat > "$T/m" <<'X'
RUN date=2026-01-02 side=linux tool=trace-to-metrics
METRIC id=M-3.latched name="latched frames" unit=frames value=300
RUN date=2026-01-02 side=linux tool=trace-to-metrics
METRIC id=M-3.latched name="latched frames" unit=frames value=299
X

sh "$S" --soc fake --date 2026-01-02 --board synth >"$T/a" 2>&1; ck exit0 '[ $? -eq 0 ]'
sh "$S" --soc fake --date 2026-01-02 --board synth --drm-info "$T/info" --metrics "$T/m" --variant plane-alpha >"$T/b"
for f in a b; do
  for h in '^# ' '^## Setup' '^## Commands' '^## Per-run figures' '^## Median and spread' '^## Variant' '^## Not measured' '^## Raw logs'; do
    ck "$f $h" "grep -q '$h' $T/$f"
  done
  ck "$f M1 M2 M3" "grep -q 'nothing about M1, M2 or M3' $T/$f"
  ck "$f not available" "grep -q 'not available (no instrument on the farm)' $T/$f"
  ck "$f logdir" "grep -q 'docs/observed/fake-metrics-2026-01-02/' $T/$f"
  ck "$f no ip/tty" "! grep -E '([0-9]+\\.){3}[0-9]+|/dev/tty' $T/$f"
done
ck "title date" "head -1 $T/a | grep -q 2026-01-02"
ck "todo rows" "[ \$(grep -c '^| [0-9] | TODO' $T/a) -eq 3 ]"
ck "variant none" "sed -n '/^## Variant/,/^## Not/p' $T/a | grep -qx none"
ck "info filled" "grep -q 'Kernel: 0.0-synthetic \\[observed 2026-01-02\\]' $T/b"
ck "host dropped" "! grep -q 10.1 $T/b"
ck "metric rows" "[ \$(grep -c '^| [12] | M-3.latched' $T/b) -eq 2 ] && grep -q '| 299 | frames |' $T/b"
ck "variant mark" "grep -q 'VARIANT: plane-alpha' $T/b"
# tag format accepted by the repo's checker
if [ -f "$D/check-doc-tags.sh" ]; then
  ck "doc tags" "sh $D/check-doc-tags.sh $T/b >/dev/null"
fi
sh "$S" --date 2026-01-02 >/dev/null 2>&1; ck "missing soc" '[ $? -ne 0 ]'
sh "$S" --soc fake >/dev/null 2>&1; ck "missing date" '[ $? -ne 0 ]'
sh "$S" --soc fake --date nope >/dev/null 2>&1; ck "bad date" '[ $? -ne 0 ]'
# check-no-board-secrets.sh scans git diffs, not files: not applicable here.
[ $fail -eq 0 ] && echo "metrics-page-skeleton.test: ok"
exit $fail
