#!/bin/bash
# Tests for check-sow-risks.sh using fake roots in a temporary directory.
set -u
here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-sow-risks.sh
tmp=$(mktemp -d "${TMPDIR:-$here}/sowrisks.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
fails=0

root=$tmp/root
mkdir -p "$root/docs" "$root/crates/x"
: > "$root/crates/x/lib.rs"
: > "$root/docs/a.md"
cat > "$root/SoW.md" <<'EOF'
## 11. Risks and mitigations

| Risk | Mitigation |
| --- | --- |
| Lease lacks planes | Probe leased resources; report topology |
| Other risk | Other mitigation |

## 13. Dependencies and assumptions

- Primary hardware access is required for M1.
EOF

expect() { # name want_rc pattern args...
    local name=$1 want=$2 pat=$3 out rc
    shift 3
    out=$(sh "$script" "$@" 2>&1); rc=$?
    if [ "$rc" -ne "$want" ] || ! printf '%s\n' "$out" | grep -qE -- "$pat"; then
        echo "FAIL $name (rc=$rc): $out"
        fails=$((fails + 1))
    else
        echo "pass $name"
    fi
}

# r_sec ID [risk] [mit] -> one passing R section on stdout
r_sec() {
    cat <<EOF
## $1 Lease topology

> Risk: ${2:-Lease lacks planes}
>
> Mitigation: ${3:-Probe leased resources; report topology}

### Materialised

Status: partly materialised

- Seen in \`docs/a.md\` (observed 2026-11-28).
- Lines \`crates/x/lib.rs:10-20\` and \`docs/a.md#anchor\`, read from source.

### Mitigation in the repository

Status: exists

- The probe in \`crates/x\`, host only.

### Closing the gap

- Open plan 12 covers it.
EOF
}
d_sec() {
    cat <<EOF
## $1 Hardware access

> ${2:-Primary hardware access is required for M1.}

### Materialised

Status: not known

- Not looked at: \`docs/a.md\`, not measured.

### Mitigation in the repository

Status: missing

- Nothing in \`docs/\`, inferred.

### Closing the gap

- A follow-up item.
EOF
}

full_file() {
    echo '# SoW risks'
    echo 'Date: 2026-11-29'
    echo
    local i
    for i in 01 02 03 04 05 06 07 08 09 10 11; do r_sec "R-$i"; echo; done
    for i in 01 02 03 04 05 06 07 08; do d_sec "D-$i"; echo; done
}

r_sec R-01 > "$tmp/r.md"
expect pass-r 0 '^ok$' --root "$root" "$tmp/r.md"
d_sec D-01 > "$tmp/d.md"
expect pass-d 0 '^ok$' --root "$root" "$tmp/d.md"
expect pass-two-files 0 '^ok$' --root "$root" "$tmp/r.md" "$tmp/d.md"
full_file > "$tmp/full.md"
expect pass-full 0 '^ok$' --full --root "$root" "$tmp/full.md"
# parts are fine without --full even with no date line
expect pass-no-full-needed 0 '^ok$' --root "$root" "$tmp/r.md"

# default file under the root
cp "$tmp/r.md" "$root/docs/sow-risks.md"
expect default-file 0 '^ok$' --root "$root"
rm "$root/docs/sow-risks.md"

# 1: wrong quote
r_sec R-01 "Lease lacks everything" > "$tmp/e.md"
expect wrong-risk-quote 1 'e.md:[0-9]+: quoted text not found verbatim' --root "$root" "$tmp/e.md"
r_sec R-01 "" "Probe nothing" > "$tmp/e.md"
expect wrong-mit-quote 1 'quoted text not found verbatim.*Probe nothing' --root "$root" "$tmp/e.md"
d_sec D-01 "Hardware is optional." > "$tmp/e.md"
expect wrong-d-quote 1 'quoted text not found verbatim' --root "$root" "$tmp/e.md"

# 2: headings and Status
r_sec R-01 | grep -v '^### Closing the gap' | grep -v 'Open plan' > "$tmp/e.md"
expect missing-heading 1 'R-01: missing heading ### Closing the gap' --root "$root" "$tmp/e.md"
r_sec R-01 | sed 's/^Status: partly materialised/Status: kind of/' > "$tmp/e.md"
expect bad-status 1 'bad Status value under ### Materialised' --root "$root" "$tmp/e.md"
r_sec R-01 | sed 's/^Status: exists/Status: present/' > "$tmp/e.md"
expect bad-mit-status 1 'bad Status value under ### Mitigation' --root "$root" "$tmp/e.md"
r_sec R-01 | grep -v '^Status: exists' > "$tmp/e.md"
expect no-status 1 'must be "Status: ...' --root "$root" "$tmp/e.md"
r_sec R-01 | sed -e 's/^### Mitigation in the repository/### TMP/' -e 's/^### Closing the gap/### Mitigation in the repository/' -e 's/^### TMP/### Closing the gap/' > "$tmp/e.md"
expect heading-order 1 'out of order' --root "$root" "$tmp/e.md"
r_sec R-01 | grep -v '^> Mitigation' > "$tmp/e.md"
expect missing-mitigation-quote 1 'exactly one "> Mitigation:"' --root "$root" "$tmp/e.md"
r_sec R-12 > "$tmp/e.md"
expect id-range 1 'id out of range' --root "$root" "$tmp/e.md"
printf '## R-1 short\n' > "$tmp/e.md"
expect malformed-heading 1 'malformed section heading' --root "$root" "$tmp/e.md"
printf '# nothing here\n' > "$tmp/e.md"
expect no-section 1 'no "## R-NN"' --root "$root" "$tmp/e.md"

# 3: untagged bullet, bullet without path
r_sec R-01 | sed 's/ (observed 2026-11-28)//' > "$tmp/e.md"
expect untagged 1 'e.md:[0-9]+: bullet has no evidence tag' --root "$root" "$tmp/e.md"
r_sec R-01 | sed 's/observed 2026-11-28/observed yesterday/' > "$tmp/e.md"
expect observed-needs-date 1 'no evidence tag' --root "$root" "$tmp/e.md"
r_sec R-01 | sed 's/^- Seen in `docs\/a.md`/- Seen in the docs/' > "$tmp/e.md"
expect no-path 1 'no backticked repository path' --root "$root" "$tmp/e.md"

# 4: missing path
r_sec R-01 | sed 's#`docs/a.md` (observed#`docs/gone.md` (observed#' > "$tmp/e.md"
expect missing-path 1 'path not found under root: docs/gone.md' --root "$root" "$tmp/e.md"
# ignored tokens (spaces, *, <, $) and directories are fine
r_sec R-01 | sed 's#^- The probe in `crates/x`, host only.#- The probe in `crates/x`, `docs/*.md` `docs/<x>.md` `$HOME/a.md` `a b/c.md`, host only.#' > "$tmp/e.md"
expect ignored-tokens 0 '^ok$' --root "$root" "$tmp/e.md"
# a wrapped bullet takes its tag from the continuation line
r_sec R-01 | sed 's#^- The probe in `crates/x`, host only.#- The probe in `crates/x`\n  continues, read from source.#' > "$tmp/e.md"
expect wrapped-bullet 0 '^ok$' --root "$root" "$tmp/e.md"

# 5: empty gap list
r_sec R-01 | grep -v 'Open plan' > "$tmp/e.md"
expect empty-gap 1 'no bullet under ### Closing the gap' --root "$root" "$tmp/e.md"

# 6: --full
full_file | sed '/^## R-05 /,/^$/d' > "$tmp/e.md"
expect full-missing-id 1 'R-05 missing' --full --root "$root" "$tmp/e.md"
{ full_file; r_sec R-03; } > "$tmp/e.md"
expect full-duplicate-id 1 'R-03 appears 2 times' --full --root "$root" "$tmp/e.md"
{ echo '# T'; echo '2026-11-29'; d_sec D-01; for i in 01 02 03 04 05 06 07 08 09 10 11; do r_sec "R-$i"; done; for i in 02 03 04 05 06 07 08; do d_sec "D-$i"; done; } > "$tmp/e.md"
expect full-order 1 'D-01 out of order' --full --root "$root" "$tmp/e.md"
full_file | sed '2d' > "$tmp/e.md"
expect full-no-date 1 'no YYYY-MM-DD date' --full --root "$root" "$tmp/e.md"
expect full-needs-all 1 'R-02 missing' --full --root "$root" "$tmp/r.md"

# 7: IPv4
{ r_sec R-01; echo; echo 'board at 192.168.1.20 here'; } > "$tmp/e.md"
expect ipv4 1 'e.md:[0-9]+: IPv4 address' --root "$root" "$tmp/e.md"

# several failures give one line each
r_sec R-01 "bad quote" | sed 's/ (observed 2026-11-28)//' > "$tmp/e.md"
out=$(sh "$script" --root "$root" "$tmp/e.md"); n=$(printf '%s\n' "$out" | wc -l)
if [ "$n" -eq 2 ]; then echo "pass two-failures-two-lines"; else echo "FAIL two-failures ($n): $out"; fails=$((fails + 1)); fi

# a final "## Follow-ups" section is accepted and its text is not checked
{ full_file; printf '\n## Follow-ups\n\n### Rows\n\nStatus: anything\n- no path or tag here\n'; } > "$tmp/e.md"
expect followups-ok 0 '^ok$' --full --root "$root" "$tmp/e.md"
{ full_file; printf '\n## Follow-ups\n\nboard at 192.168.1.20\n'; } > "$tmp/e.md"
expect followups-ipv4 1 'IPv4 address' --full --root "$root" "$tmp/e.md"

# exit 2
expect no-file 2 'not found' --root "$root" "$tmp/nope.md"
expect no-root 2 'root .* not found' --root "$tmp/nope" "$tmp/r.md"
expect no-default-file 2 'sow-risks.md not found' --root "$root"
mkdir "$tmp/nosow"
expect no-sow 2 'SoW.md not found' --root "$tmp/nosow" "$tmp/r.md"
expect bad-option 2 'unknown option' --bogus "$tmp/r.md"
expect root-needs-arg 2 'usage' --root

if [ "$fails" -ne 0 ]; then
    echo "$fails failure(s)"
    exit 1
fi
echo "all passed"
