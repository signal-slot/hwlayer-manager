#!/bin/sh
# Host test for scripts/lease-bypass-judge.py. The fixtures are read from
# source; no board, no device. Run: sh scripts/lease-bypass-judge.test.sh
d=$(cd "$(dirname "$0")" && pwd)
tool=$d/lease-bypass-judge.py
F=$d/lease-bypass-judge-fixtures
tmp=$(mktemp -d "${TMPDIR:-/tmp}/lbj-test.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
fail=0
ok() { echo "ok   $1"; }
py() { python3 -I "$tool" "$@"; }

# ck <name> <got> <want>
ck() {
    if [ "$2" = "$3" ]; then ok "$1"; else echo "FAIL $1:"; echo "  got  [$2]"; echo "  want [$3]"; fail=1; fi
}

# case_run <name> <exit> <BYPASS line> [args...]
case_run() {
    name=$1; want_exit=$2; want_line=$3
    shift 3
    out=$(py "$@" 2>&1)
    got_exit=$?
    ck "$name exit" "$got_exit" "$want_exit"
    ck "$name overall" "$(printf '%s\n' "$out" | grep '^BYPASS ')" "$want_line"
}

A=$F/case-a-lessor-not-master.clients
B=$F/case-a-modeset-client-not-master.clients
C=$F/case-b-proper-lease.clients
D=$F/dlm-weston-lessee-harness-lessee.clients
E=$F/clients-with-name-and-id-column.clients
Z=$F/clients-empty.clients

# weston modesets the panel, drm-lease-manager hands out the leases, the
# harness draws on one of them: the 2026-12-20 case-a cast.
ROLE_A="--role weston=master --role drm-lease-manager=lessor --role drm-harness=lessee"
ROLE_B="--role weston=master --role drm-harness=master"
ROLE_C="--role drm-lease-manager=lessor --role drm-harness=lessee"

# --- the 2026-12-20 case-a shapes must judge NEEDED -------------------------
# The lease manager created and handed out a lease while it was not master.
case_run case-a-lessor 1 \
    "BYPASS NEEDED reason=lessor-not-master detail=drm-lease-manag(4221) snapshots=1 needed=1 unknown=0 not-needed=0 labels-unused=-" \
    $ROLE_A $A
ck "case-a-lessor snapshot" \
    "$(py $ROLE_A $A | grep '^SNAPSHOT ')" \
    "SNAPSHOT name=case-a-lessor-not-master.clients#1 section=clients clients=3 labelled=3 master-y=2 master-n=1 verdict=NEEDED reason=lessor-not-master detail=drm-lease-manag(4221)"
# A label longer than the comm it was truncated from still matches.
ck "case-a-lessor truncated-label" \
    "$(py --role drm-lease-manager=lessor $A | sed -n '1p' | grep -o 'reason=[a-z-]*')" \
    "reason=lessor-not-master"

# Weston modeset the DSI panel while it was not master; two tables in one file.
case_run case-a-modeset 1 \
    "BYPASS NEEDED reason=modeset-client-not-master detail=weston(4305) snapshots=2 needed=2 unknown=0 not-needed=0 labels-unused=-" \
    $ROLE_B $B
ck "case-a-modeset snapshot-1" \
    "$(py $ROLE_B $B | sed -n '1p')" \
    "SNAPSHOT name=case-a-modeset-client-not-master.clients#1 section=clients clients=2 labelled=2 master-y=1 master-n=1 verdict=NEEDED reason=modeset-client-not-master detail=weston(4305)"
ck "case-a-modeset snapshot-2" \
    "$(py $ROLE_B $B | sed -n '2p')" \
    "SNAPSHOT name=case-a-modeset-client-not-master.clients#2 section=clients clients=1 labelled=1 master-y=0 master-n=1 verdict=NEEDED reason=modeset-client-not-master detail=weston(4305)"
# The `CLIENT dri=0 ...` line of a holders section is not a second table.
ck "case-a-modeset tables" "$(py $ROLE_B $B | grep -c '^SNAPSHOT ')" 2

# --- a proper lease run must judge NOT-NEEDED -------------------------------
case_run case-b-proper 0 \
    "BYPASS NOT-NEEDED reason=all-labelled-clients-master detail=- snapshots=1 needed=0 unknown=0 not-needed=1 labels-unused=-" \
    $ROLE_C $C
ck "case-b-proper snapshot" \
    "$(py $ROLE_C $C | grep '^SNAPSHOT ')" \
    "SNAPSHOT name=case-b-proper-lease.clients#1 section=clients clients=3 labelled=3 master-y=3 master-n=0 verdict=NOT-NEEDED reason=all-labelled-clients-master detail=-"

# The shape the coming lessee session is expected to have (synthetic, not
# observed): the lessor and both lessees are master of the card or of a lease.
case_run lessee-shape 0 \
    "BYPASS NOT-NEEDED reason=all-labelled-clients-master detail=- snapshots=1 needed=0 unknown=0 not-needed=1 labels-unused=-" \
    --role drm-lease-manager=lessor --role weston=lessee --role drm-harness=lessee $D

# --- header-driven parsing --------------------------------------------------
# A kernel that also prints the name and id columns still parses.
case_run name-id-columns 0 \
    "BYPASS NOT-NEEDED reason=all-labelled-clients-master detail=- snapshots=1 needed=0 unknown=0 not-needed=1 labels-unused=-" \
    $ROLE_C $E

# --- UNKNOWN ----------------------------------------------------------------
# An empty table says nothing about who drew. Every label went unused.
case_run empty-table 3 \
    "BYPASS UNKNOWN reason=no-clients detail=- snapshots=1 needed=0 unknown=1 not-needed=0 labels-unused=drm-harness,drm-lease-manager,weston" \
    $ROLE_A $Z
# Clients without any role label: nothing to judge.
noargs=$(py $A 2>&1)
ck "no-labels exit" "$(py $A >/dev/null 2>&1; echo $?)" 3
ck "no-labels reason" "$(printf '%s\n' "$noargs" | grep -o 'reason=[a-z-]*' | tail -1)" "reason=no-role-labels"
# A label that matches no row is reported as unused.
unmatched=$(py --role nope=master $A 2>&1)
ck "no-labels-unused exit" "$(py --role nope=master $A >/dev/null 2>&1; echo $?)" 3
ck "no-labels-unused reason" "$(printf '%s\n' "$unmatched" | grep -o 'reason=[a-z-]*' | tail -1)" "reason=no-role-labels"
ck "no-labels-unused list" "$(printf '%s\n' "$unmatched" | grep -o 'labels-unused=[^ ]*')" "labels-unused=nope"
# A file with no clients table at all.
printf 'no drm table here\n' > "$tmp/blank.txt"
ck "no-table exit" "$(py "$tmp/blank.txt" >/dev/null 2>&1; echo $?)" 3
ck "no-table reason" "$(py "$tmp/blank.txt" 2>&1 | grep -o 'reason=[a-z-]*')" "reason=no-clients-tables"

# --- mixed snapshots: NEEDED wins over UNKNOWN and over NOT-NEEDED ---------
case_run mixed 1 \
    "BYPASS NEEDED reason=modeset-client-not-master detail=weston(4305) snapshots=3 needed=2 unknown=1 not-needed=0 labels-unused=-" \
    $ROLE_B $B $Z
ck "mixed snapshot-count" "$(py $ROLE_B $B $Z | grep -c '^SNAPSHOT ')" 3

# --- stdin ------------------------------------------------------------------
ck "stdin exit" "$(cat $A | py $ROLE_A >/dev/null 2>&1; echo $?)" 1
ck "stdin name" "$(cat $A | py $ROLE_A - 2>&1 | grep -o 'name=[^ ]*')" "name=stdin#1"

# --- usage ------------------------------------------------------------------
py </dev/null >/dev/null 2>&1
ck "empty-stdin exit" "$?" 2
py --role weston $A >/dev/null 2>&1
ck "bad-role-form exit" "$?" 2
py --role weston=server $A >/dev/null 2>&1
ck "bad-role-value exit" "$?" 2
py --role =lessee $A >/dev/null 2>&1
ck "bad-role-command exit" "$?" 2
py "$d/does-not-exist.clients" >/dev/null 2>&1
ck "missing-file exit" "$?" 2
py --help >/dev/null 2>&1
ck "help exit" "$?" 0

# --- no address or host name in the tool or the fixtures --------------------
hits=$(grep -nEi '([0-9]{1,3}\.){3}[0-9]{1,3}|[A-Za-z0-9_-]+\.(local|lan|internal)|ssh |scp ' \
    "$tool" "$d/lease-bypass-judge-README.md" $F/* 2>/dev/null)
ck no-addresses "${hits:-none}" "none"

if [ $fail -eq 0 ]; then echo "lease-bypass-judge: all ok"; else echo "lease-bypass-judge: FAILURES"; fi
exit $fail