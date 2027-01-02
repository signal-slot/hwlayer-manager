#!/bin/sh
# Run the steps of the "checks" job of the pull-request CI locally (the
# arm-backend and msrv jobs of ci.yml are not run).
#
# The step list below must follow .github/workflows/ci.yml (documented in
# docs/ci.md). When a step is added, changed or removed there, change it here
# in the same commit.
#
# Usage: sh scripts/check-all.sh [--keep-going] [--cross] [--lint]
#   --keep-going  run every step even after a failure (default: stop at the
#                 first failure)
#   --cross       also run the aarch64 cross-build steps of ci.yml. They use
#                 scripts/cross-aarch64.sh, which adds the
#                 aarch64-unknown-linux-musl rustup target on first use.
#   --lint        after the CI steps, also run the repository's lint scripts
#                 that exist: check-doc-links.sh, check-zephyr-apps.sh,
#                 check-ffi-header.sh, check-doc-tags.sh,
#                 check-no-board-secrets.sh, check-commit-subjects.sh and
#                 check-feasibility-doc.sh (on docs/imx95-zephyr-feasibility.md),
#                 check-wp5-docs.sh and check-readme-docs.sh (docs/README.md
#                 links every entry of docs/),
#                 then the self-tests check-arm-link.test.sh,
#                 check-no-farm-ids.test.sh, check-feasibility-doc.test.sh and
#                 m2-compare-report.test.sh, then imx95-m7-rproc.test.sh,
#                 imx95-observe.test.sh, check-m2-acceptance.test.sh,
#                 check-wp5-claims.test.sh, check-wp5-docs.test.sh and
#                 imx95-m7-uart-capture.test.sh (no tools needed; the last
#                 one reads a regular-file fixture, no serial device),
#                 further self-tests named one by one in the script (there is
#                 no glob: a test that is not named is not run;
#                 scripts/run-script-tests.sh runs every one), each skipped
#                 with a message when it or a tool it needs is missing,
#                 the WP0 Later tests (check-wp0-later-pages, wp0-later-run,
#                 wp0-later-summary, wp0-later-synthetic),
#                 m2-pipeline.test.sh and m2scene-trace.test.sh (the first is
#                 skipped when python3 is missing, the second when python3 or
#                 cargo is),
#                 the M3-03 host tests (GO-bit sampler, params, console
#                 compare, trace-extract, r5f-run, report check, map-symbol,
#                 photo manifest, scenes, params-check, sanitize, report skeleton, link probe; python3 or
#                 cc needed except by the report check, no device; the
#                 link-probe check itself prints SKIP without the Zephyr
#                 environment).
#                 the AM62P R5F run-script, driver and summary tests
#                 (am62p-r5f-run*, exit-session, repeat-runs, sweep-summary,
#                 pmu-calib, board-report-skeleton, linkprobe-session-dryrun),
#                 the report checks for the readiness, exit-paths and
#                 link-probe repeat reports and check-torizon-final on the
#                 reports that exist, and check-x10-am62p-citations without
#                 --require; each is skipped with a message when missing.
#                 The pre-composition budget and RT1170 self-tests
#                 (precomposition-budget, build-rt1170-apps,
#                 rt1170-engine-producer-report, rt1170-blend-bench-report,
#                 rt1170-blend-vs-memory, rt1170-log-pipeline,
#                 rt1170-frame-bench-report, rt1170-latch-report,
#                 rt1170-blend-bounds, rt1170-clock-check,
#                 rt1170-lcdifv2-report, rt1170-elcdif-underflow-report,
#                 rt1170-frame-bounds, rt1170-tcm-compare,
#                 rt1170-bench-log-damage, rt1170-lcdifv2-log-damage,
#                 rt1170-elcdif-underflow-log-damage,
#                 rt1170-budget-scenarios, rt1170-vsync-report,
#                 rt1170-blend-page, rt1170-blend-check-report,
#                 precomposition-max-covered, rt1170-blend-loop-check,
#                 rt1170-latch-log-damage, check-rt1170-pages,
#                 rt1170-sync-mem-bounds) and the host
#                 tests under tests/board/ (rt1170_blend_bench/host/extract-test,
#                 rt1170_mem_bench/host/summary-test,
#                 rt1170_sync_bench/host/summary-test); all but
#                 build-rt1170-apps need python3, none needs a board or Zephyr,
#                 and each is skipped with a message when missing.
#                 The three that take a base ref get origin/main and are
#                 skipped with a message when it does not resolve.
#                 These are not CI steps; without --lint nothing changes.
#
# Every invocation also runs the unconditional script self-tests and tree
# lints below the CI steps (the loops that check for a missing script or a
# missing tool and SKIP with a message). These include the liftoff
# generated-sweep ones: the self-tests liftoff-board-sweep,
# liftoff-real-table (python3), liftoff-sweep-vs-fake (python3),
# check-liftoff-sweep-page and check-no-sweep-frames (git), and the lints
# check-no-sweep-frames (over the git tree) and check-liftoff-sweep-page
# (over the docs/liftoff-board-sweep-*-YYYY-MM-DD.md pages that exist; the
# checker skips the comparison page and passes when no page exists yet).
# The board timing ones are registered the same way: the self-tests
# cpu-governor-pin, liftoff-apply-timing (python3) and
# check-liftoff-timing-page, and the lint check-liftoff-timing-page (over the
# docs/liftoff-board-timing-* and liftoff-board-nanopc-t6-cluster-afbc-* pages
# that exist; SKIP when there are none).
#
# Nothing is installed by this script, except that with --cross
# scripts/cross-aarch64.sh may add a rustup target or a private rustup (see
# above). A missing thumbv7em-none-eabihf target is reported with the rustup
# command to run.
set -eu

keep_going=0
cross=0
lint=0
for a in "$@"; do
    case $a in
        --keep-going) keep_going=1 ;;
        --cross) cross=1 ;;
        --lint) lint=1 ;;
        -h|--help) sed -n '2,${/^set -eu$/q;p;}' "$0"; exit 0 ;;
        *) echo "unknown argument: $a" >&2; exit 2 ;;
    esac
done

cd "$(dirname "$0")/.."

T=thumbv7em-none-eabihf
if ! rustup target list --installed 2>/dev/null | grep -qx "$T"; then
    echo "FAIL  target $T is not installed (nothing was run)"
    echo "      install it with: rustup target add $T"
    exit 1
fi

pass=0
fail=0
failed=""

summary() {
    echo "----"
    echo "summary: $pass passed, $fail failed"
    if [ -n "$failed" ]; then
        echo "failed steps:$failed"
    fi
}

# step NAME CMD...: run CMD, print PASS/FAIL, stop on failure unless --keep-going.
step() {
    name=$1
    shift
    echo "==> $name: $*"
    if "$@"; then
        echo "PASS  $name"
        pass=$((pass + 1))
    else
        echo "FAIL  $name"
        fail=$((fail + 1))
        failed="$failed
  $name"
        if [ "$keep_going" -eq 0 ]; then
            summary
            exit 1
        fi
    fi
}

step "cargo fmt" cargo fmt --all --check
step "cargo clippy" cargo clippy --locked --workspace --all-targets -- -D warnings
step "cargo test" cargo test --locked --workspace
step "build composition-core ($T)" \
    cargo build --locked -p composition-core --target "$T"
step "build composition-ffi-staticlib ($T, no std, release)" \
    cargo build --locked -p composition-ffi-staticlib --no-default-features \
    --features panic-handler --target "$T" --release

if [ "$cross" -eq 1 ]; then
    step "cross aarch64: composition-drm" \
        scripts/cross-aarch64.sh --locked -p composition-drm
    step "cross aarch64: probe example" \
        scripts/cross-aarch64.sh --locked -p composition-drm --example probe
    step "cross aarch64: drm-harness" \
        scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
fi

# shell_for FILE: print bash when the first line of FILE names bash (sh may be
# dash), sh otherwise.
shell_for() {
    first=""
    IFS= read -r first <"$1" || true
    case $first in
        '#!'*bash*) echo bash ;;
        *) echo sh ;;
    esac
}

# Script self-tests and lints that run on every invocation. A script that is
# not on the tree is skipped with a message.
for t in format-cut-report decode-modifiers scrub-kms-dump \
    kms-dump-diff check-fixture-provenance check-profile-tags check-test-data sweep-summary \
    profile-check-expect check-no-board-secrets sweep-to-fixture \
    board-run-bundle; do
    f=scripts/$t.test.sh
    if [ ! -f "$f" ]; then
        echo "SKIP  script test $t: $f does not exist"
        continue
    fi
    step "script test $t" "$(shell_for "$f")" "$f"
done
# Board regression wrapper and its page checker (synthetic pictures and logs;
# the wrapper calls python3).
for t in board-regression board-regression-rpi5-compare check-board-regression-page check-board-regression-all; do
    f=scripts/$t.test.sh
    if [ ! -f "$f" ]; then
        echo "SKIP  script test $t: $f does not exist"
        continue
    fi
    if ! command -v python3 >/dev/null 2>&1; then
        echo "SKIP  script test $t: missing tool(s): python3"
        continue
    fi
    step "script test $t" sh "$f"
done
for l in check-fixture-provenance check-test-data check-profile-tags; do
    f=scripts/$l.sh
    if [ ! -f "$f" ]; then
        echo "SKIP  lint $l: $f does not exist"
        continue
    fi
    step "lint $l" "$(shell_for "$f")" "$f"
done
# Committed board-regression pages and baselines (compare needs python3).
if [ ! -f scripts/check-board-regression-all.sh ]; then
    echo "SKIP  lint check-board-regression-all: scripts/check-board-regression-all.sh does not exist"
elif ! command -v python3 >/dev/null 2>&1; then
    echo "SKIP  lint check-board-regression-all: missing tool(s): python3"
else
    step "lint check-board-regression-all" sh scripts/check-board-regression-all.sh
fi
# Liftoff generated-sweep tool self-tests (synthetic inputs, host only; no
# board is used). The name:tools list gives the tools a test needs (empty =
# none); each is skipped with a message when a tool is missing. They run with
# bash: four of the five use bash features (here-strings, local).
for tt in liftoff-board-sweep: liftoff-real-table:python3 \
    liftoff-sweep-vs-fake:python3 check-liftoff-sweep-page: \
    check-no-sweep-frames:git cpu-governor-pin: \
    liftoff-apply-timing:python3 check-liftoff-timing-page:; do
    t=${tt%%:*}
    tools=${tt#*:}
    f=scripts/$t.test.sh
    if [ ! -f "$f" ]; then
        echo "SKIP  script test $t: $f does not exist"
        continue
    fi
    missing=""
    for tool in $(echo "$tools" | tr , ' '); do
        command -v "$tool" >/dev/null 2>&1 || missing="$missing $tool"
    done
    if [ -n "$missing" ]; then
        echo "SKIP  script test $t: missing tool(s):$missing"
        continue
    fi
    step "script test $t" bash "$f"
done
# Generated sweep frame files must not be committed; the checker lists the
# git tree when it gets no path (needs git).
f=scripts/check-no-sweep-frames.sh
if [ ! -f "$f" ]; then
    echo "SKIP  lint check-no-sweep-frames: $f does not exist"
elif ! command -v git >/dev/null 2>&1; then
    echo "SKIP  lint check-no-sweep-frames: missing tool(s): git"
else
    step "lint check-no-sweep-frames" sh "$f"
fi
# The dated board sweep pages that exist (docs/liftoff-board-sweep-<board>-
# YYYY-MM-DD.md): the checker's default run covers every page that matches,
# skips the comparison page and passes when no page exists yet. It is a bash
# script (process substitution).
f=scripts/check-liftoff-sweep-page.sh
if [ ! -f "$f" ]; then
    echo "SKIP  lint check-liftoff-sweep-page: $f does not exist"
else
    step "lint check-liftoff-sweep-page" bash "$f"
fi
# The dated board timing pages that exist (docs/liftoff-board-timing-*): the
# checker's default run passes with SKIP when there are none.
f=scripts/check-liftoff-timing-page.sh
if [ ! -f "$f" ]; then
    echo "SKIP  lint check-liftoff-timing-page: $f does not exist"
else
    step "lint check-liftoff-timing-page" bash "$f"
fi

if [ "$lint" -eq 1 ]; then
    for l in check-doc-links check-zephyr-apps check-ffi-header check-doc-tags \
        check-no-board-secrets check-commit-subjects check-feasibility-doc \
        check-wp5-docs check-readme-docs; do
        f=scripts/$l.sh
        if [ ! -f "$f" ]; then
            echo "SKIP  lint $l: $f does not exist"
            continue
        fi
        case $l in
        check-ffi-header|check-no-board-secrets|check-commit-subjects)
            if ! git rev-parse --verify -q origin/main >/dev/null 2>&1; then
                echo "SKIP  lint $l: origin/main does not resolve"
                continue
            fi
            # check-ffi-header is a bash script (process substitution).
            run=sh
            if [ "$l" = check-ffi-header ]; then
                run=bash
            fi
            step "lint $l" "$run" "$f" origin/main
            ;;
        *)
            step "lint $l" "$f"
            ;;
        esac
    done
    for t in check-arm-link check-no-farm-ids check-feasibility-doc \
        m2-compare-report; do
        f=scripts/$t.test.sh
        if [ ! -f "$f" ]; then
            echo "SKIP  script test $t: $f does not exist"
            continue
        fi
        step "script test $t" "$(shell_for "$f")" "$f"
    done
    # Tests written for bash; the name:tools list gives the tools a test needs
    # (empty = none). They are skipped with a message when a tool is missing.
    for tt in imx95-m7-rproc: imx95-observe: check-m2-acceptance: \
        m2-pipeline:python3 m2scene-trace:python3,cargo \
        imx95-observe-summary:python3 imx95-m7-log: host-demo: \
        prepare-zephyr: imx95-session: check-doc-links:git \
        trace-to-metrics:python3 alpha-mode-expect:python3 \
        am62p-dss-regs:python3 am62p-dss-regdump:python3 am62p-dss-regdump-roundtrip:python3 am62p-scenes:python3 am62p-torizon-check: am62p-torizon-check-fake-ssh: \
        am62p-torizon-check-extra: \
        board-scenarios: build-zephyr-apps: check-am62p-board-env: \
        check-board-results: check-commit-subjects:git check-doc-tags: \
        check-ffi-header:git check-liftoff-crosscheck:cargo,git \
        check-m3-report: check-photo-metadata:python3 check-test-data:git \
        check-zephyr-apps: display-guard: picture-hook: \
        scenario-expect:python3 scenario-report:python3 \
        twoplane-expect:python3 check-readme-docs: \
        check-wp5-claims: check-wp5-docs: imx95-m7-uart-capture: \
        check-wp0-later-pages: wp0-later-run: \
        wp0-later-summary:python3 wp0-later-synthetic:python3 \
        am62p-gobit-sample:python3 am62p-m3-03-params:python3 \
        am62p-m3-03-console-compare:python3 am62p-trace-extract-m3-03:python3 \
        am62p-r5f-run-m3-03:python3 check-m3-03-report: \
        map-symbol-provider:python3 am62p-photo-manifest:python3 \
        am62p-scenes-m3-03:python3 check-am62p-m3-03-params:cc \
        check-am62p-m3-03-sanitize:cc am62p-m3-03-report-skeleton:python3 \
        check-am62p-m3-03-link:python3 \
        am62p-r5f-run: am62p-r5f-run-signals: am62p-r5f-exit-session: \
        am62p-r5f-repeat-runs: am62p-sweep-summary:python3 \
        am62p-r5f-linkprobe-session-dryrun: am62p-r5f-pmu-calib:python3 \
        am62p-r5f-board-report-skeleton:python3 \
        am62p-r5f-readiness-session-dryrun: am62p-r5f-readiness-summary:python3 \
        check-am62p-r5f-readiness-report: check-am62p-r5f-exit-paths-report: \
        check-am62p-r5f-linkprobe-repeat-report: check-torizon-final: \
        check-x10-am62p-citations: compose-latch-metrics:python3 \
        precompose-bench-board-run:python3 precompose-bench-runs:python3 \
        precompose-frame-fit:python3 check-precompose-page: \
        precompose-bench-summary:python3 precompose-board-conditions: \
        check-precompose-observed-page: precomposition-budget:python3 \
        build-rt1170-apps: rt1170-engine-producer-report:python3 \
        rt1170-blend-bench-report:python3 rt1170-blend-vs-memory:python3 \
        rt1170-log-pipeline:python3 rt1170-frame-bench-report:python3 \
        rt1170-latch-report:python3 rt1170-blend-bounds:python3 \
        rt1170-clock-check:python3 rt1170-lcdifv2-report:python3 \
        rt1170-elcdif-underflow-report:python3 rt1170-frame-bounds:python3 \
        rt1170-tcm-compare:python3 \
        rt1170-bench-log-damage:python3 rt1170-lcdifv2-log-damage:python3 \
        rt1170-elcdif-underflow-log-damage:python3 \
        rt1170-budget-scenarios:python3 rt1170-vsync-report:python3 \
        rt1170-blend-page:python3 rt1170-blend-check-report:python3 \
        precomposition-max-covered:python3 \
        rt1170-blend-loop-check:python3 rt1170-latch-log-damage:python3 \
        check-rt1170-pages:python3 rt1170-sync-mem-bounds:python3 \
        check-presented-compose-page:python3 \
        presented-compose-summary:python3 presented-frame-terms:python3; do
        t=${tt%%:*}
        tools=${tt#*:}
        f=scripts/$t.test.sh
        if [ ! -f "$f" ]; then
            echo "SKIP  script test $t: $f does not exist"
            continue
        fi
        missing=""
        for tool in $(echo "$tools" | tr , ' '); do
            command -v "$tool" >/dev/null 2>&1 || missing="$missing $tool"
        done
        if [ -n "$missing" ]; then
            echo "SKIP  script test $t: missing tool(s):$missing"
            continue
        fi
        step "script test $t" bash "$f"
    done
    # The readiness board app's own host test lives next to the app (it honours
    # TMPDIR through mktemp, like the tests above).
    f=tests/board/am62p_r5f_readiness/host/check-readiness-log.test.sh
    if [ ! -f "$f" ]; then
        echo "SKIP  script test check-readiness-log: $f does not exist"
    else
        step "script test check-readiness-log" sh "$f"
    fi
    # The host tests of the RT1170 board apps' log readers live next to the
    # apps; each needs python3 (no board, no Zephyr).
    for t in rt1170_blend_bench/host/extract-test \
        rt1170_mem_bench/host/summary-test \
        rt1170_sync_bench/host/summary-test; do
        f=tests/board/$t.sh
        if [ ! -f "$f" ]; then
            echo "SKIP  script test $t: $f does not exist"
            continue
        fi
        if ! command -v python3 >/dev/null 2>&1; then
            echo "SKIP  script test $t: missing tool(s): python3"
            continue
        fi
        step "script test $t" sh "$f"
    done
    # The link-probe check needs the Zephyr environment (ZEPHYR_WORKSPACE,
    # ZEPHYR_SDK_INSTALL_DIR, YAKOGL_DIR); without it the script prints a
    # "SKIP: <reason>" line and exits 0, which is a skip, not a pass.
    f=scripts/check-am62p-m3-03-link.sh
    if [ ! -f "$f" ]; then
        echo "SKIP  script check-am62p-m3-03-link: $f does not exist"
    else
        step "script check-am62p-m3-03-link (prints SKIP without the Zephyr environment)" sh "$f"
    fi
    # Report checks of the AM62P R5F board sessions (plan 420). Each runs on
    # the reports that exist and is skipped with a SKIP line when its script
    # or every report is missing. The citation check runs without --require.
    f=scripts/check-torizon-final.sh
    reps=$(ls docs/fences/am62p-r5f-readiness-*.md \
        docs/am62p-r5f-exit-paths-run-report-*.md \
        docs/am62p-r5f-link-probe-repeat-run-report-*.md 2>/dev/null || true)
    if [ ! -f "$f" ]; then
        echo "SKIP  lint check-torizon-final: $f does not exist"
    elif [ -z "$reps" ]; then
        echo "SKIP  lint check-torizon-final: no AM62P R5F board report exists"
    else
        # shellcheck disable=SC2086
        step "lint check-torizon-final" sh "$f" $reps
    fi
    f=scripts/check-am62p-r5f-readiness-report.sh
    if [ ! -f "$f" ]; then
        echo "SKIP  lint check-am62p-r5f-readiness-report: $f does not exist"
    else
        found=0
        for r in docs/fences/am62p-r5f-readiness-*.md; do
            [ -f "$r" ] || continue
            found=1
            step "lint check-am62p-r5f-readiness-report $r" sh "$f" "$r"
        done
        [ "$found" -eq 1 ] || echo "SKIP  lint check-am62p-r5f-readiness-report: no docs/fences/am62p-r5f-readiness-*.md"
    fi
    for l in check-am62p-r5f-exit-paths-report check-am62p-r5f-linkprobe-repeat-report; do
        f=scripts/$l.sh
        if [ ! -f "$f" ]; then
            echo "SKIP  lint $l: $f does not exist"
            continue
        fi
        step "lint $l" sh "$f"
    done
    f=scripts/check-x10-am62p-citations.sh
    if [ ! -f "$f" ]; then
        echo "SKIP  lint check-x10-am62p-citations: $f does not exist"
    else
        step "lint check-x10-am62p-citations" sh "$f"
    fi
fi

# Commits pinned in docs/wp5-demo.md must exist (exit 1 or 2 fails the step; a
# warn line for a SHA outside this repository does not).
f=scripts/check-wp5-demo-pins.sh
if [ ! -f "$f" ]; then
    echo "SKIP  lint check-wp5-demo-pins: $f does not exist"
else
    step "lint check-wp5-demo-pins" sh "$f"
fi

# Plan 470's WP5 acceptance criteria c1-c6 (exit 1 if any criterion fails).
f=scripts/check-wp5-acceptance.sh
if [ ! -f "$f" ]; then
    echo "SKIP  lint check-wp5-acceptance: $f does not exist"
else
    step "lint check-wp5-acceptance" sh "$f"
fi

# composition-core must declare no dependencies.
f=scripts/check-core-no-deps.sh
if [ ! -f "$f" ]; then
    echo "SKIP  lint check-core-no-deps: $f does not exist"
else
    step "lint check-core-no-deps" sh "$f"
fi

# M3 host checks for the AM62P R5F (armv7r-none-eabihf). They run in their
# skip-friendly mode (no --strict): a missing target, clang or arm gcc prints a
# SKIP/skipped verdict and exits 0, so a node without them still passes. Each
# script's own output, including its verdict line (ARMV7R ..., PASS/FAIL/SKIP,
# skipped), is shown under its step.
for l in check-armv7r-build check-ffi-r5f-link check-am62p-r5f-c; do
    f=scripts/$l.sh
    if [ ! -f "$f" ]; then
        echo "SKIP  m3 host check $l: $f does not exist"
        continue
    fi
    step "m3 host check $l" sh "$f"
done

summary
[ "$fail" -eq 0 ]
