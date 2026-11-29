#!/bin/bash
# Fixture test for scripts/check-doc-tags-rows.sh (fixtures under $TMPDIR).
set -u
here=$(cd "$(dirname "$0")" && pwd) || exit 2
script=$here/check-doc-tags-rows.sh
tmp=$(mktemp -d "${TMPDIR:-/tmp}/doctags-rows.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT
fail=0

# check NAME WANT_RC FILE SECTION [PATTERN ...]: compare rc and output lines.
check() {
    local name=$1 want=$2 f=$3 sec=$4 rc p
    shift 4
    sh "$script" "$f" "$sec" >"$tmp/out" 2>&1
    rc=$?
    if [ "$rc" -ne "$want" ]; then
        echo "FAIL $name: want rc=$want got rc=$rc"
        sed 's/^/     /' "$tmp/out"
        fail=1
        return
    fi
    for p in "$@"; do
        if ! grep -qF -- "$p" "$tmp/out"; then
            echo "FAIL $name: output lacks '$p'"
            sed 's/^/     /' "$tmp/out"
            fail=1
            return
        fi
    done
    echo "ok   $name"
}

cat >"$tmp/all.md" <<'EOM'
# Doc

## Target
| Claim | Evidence |
| --- | --- |
| a | observed 2026-11-28 |
| b | Read from source |
| c | inferred |
EOM
check all-tagged 0 "$tmp/all.md" Target 'rows checked: 3, untagged: 0'

cat >"$tmp/one.md" <<'EOM'
# Doc

## Target
| Claim | Evidence |
| --- | --- |
| a | observed |
| b | unknown |
EOM
check one-untagged 1 "$tmp/one.md" Target 'UNTAGGED 7: | b | unknown |' 'rows checked: 2, untagged: 1'

check missing-section 2 "$tmp/all.md" Nope
check missing-file 2 "$tmp/none.md" Target

cat >"$tmp/other.md" <<'EOM'
## Before
| x | y |
| - | - |
| bad | none |

## Target
| Claim | Evidence |
|---|---|
| a | observed |

## After
| x | y |
| - | - |
| bad | none |
EOM
check other-sections-ignored 0 "$tmp/other.md" Target 'rows checked: 1, untagged: 0'

cat >"$tmp/nested.md" <<'EOM'
## Target
| Claim | Evidence |
|---|---|
| a | observed |

### Sub
| Claim | Evidence |
|---|---|
| deep | nothing |

#### Subsub
text

## Next
| x | y |
|---|---|
| bad | none |
EOM
check nested-included 1 "$tmp/nested.md" Target 'UNTAGGED 9: | deep | nothing |' 'rows checked: 2, untagged: 1'

exit "$fail"
