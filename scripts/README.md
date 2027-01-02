# Scripts

Host-side checks and tools. Each script with a README is listed below by
subject; the README gives its usage, inputs and exit codes, and most scripts
have a `.test.sh` beside them. `check-all.sh` runs the steps of the CI `checks`
job locally (its aarch64 cross-builds only with `--cross`; not the `arm-backend`
or `msrv` jobs), along with script self-tests and lints of its own. Scripts
that talk to a board need access that this repository does not provide;
board addresses and credentials never go into files here
(`check-no-board-secrets.sh`, `check-no-farm-ids.sh`).

Data that tests read is under [`testdata/`](testdata/).

## Repository checks (lints, page and report checks)

- [`check-agl-weston15-patches`](check-agl-weston15-patches-README.md)
- [`check-all`](check-all-README.md)
- [`check-am62p-a53-producer-report`](check-am62p-a53-producer-report-README.md)
- [`check-am62p-dss-regdump-decodes`](check-am62p-dss-regdump-decodes-README.md)
- [`check-am62p-dss-regdump-page`](check-am62p-dss-regdump-page-README.md)
- [`check-am62p-m3-03-link`](check-am62p-m3-03-link-README.md)
- [`check-am62p-m3-03-params`](check-am62p-m3-03-params-README.md)
- [`check-am62p-r5f-exit-paths-report`](check-am62p-r5f-exit-paths-report-README.md)
- [`check-am62p-r5f-linkprobe-repeat-report`](check-am62p-r5f-linkprobe-repeat-report-README.md)
- [`check-am62p-r5f-readiness-report`](check-am62p-r5f-readiness-report-README.md)
- [`check-am62p-tidss-page`](check-am62p-tidss-page-README.md)
- [`check-arm-link`](check-arm-link-README.md)
- [`check-armv7r-build`](check-armv7r-build-README.md)
- [`check-board-regression-all`](check-board-regression-all-README.md)
- [`check-board-regression-page`](check-board-regression-page-README.md)
- [`check-board-results`](check-board-results-README.md)
- [`check-board-scripts-posix`](check-board-scripts-posix-README.md)
- [`check-c-header`](check-c-header-README.md)
- [`check-capabilities-afbc-cursor`](check-capabilities-afbc-cursor-README.md)
- [`check-cetrace-log`](check-cetrace-log-README.md)
- [`check-coexistence-page`](check-coexistence-page-README.md)
- [`check-commit-subjects`](check-commit-subjects-README.md)
- [`check-demo-paths`](check-demo-paths-README.md)
- [`check-doc-links`](check-doc-links-README.md)
- [`check-doc-tags`](check-doc-tags-README.md)
- [`check-doc-tags-rows`](check-doc-tags-rows-README.md)
- [`check-evidence-tags`](check-evidence-tags-README.md)
- [`check-feasibility-doc`](check-feasibility-doc-README.md)
- [`check-fence-board-page`](check-fence-board-page-README.md)
- [`check-fence-order`](check-fence-order-README.md)
- [`check-ffi-header`](check-ffi-header-README.md)
- [`check-ffi-r5f-link`](check-ffi-r5f-link-README.md)
- [`check-fixture-provenance`](check-fixture-provenance-README.md)
- [`check-header-sync`](check-header-sync-README.md)
- [`check-imx8mp-x2-docs`](check-imx8mp-x2-docs-README.md)
- [`check-liftoff-crosscheck`](check-liftoff-crosscheck-README.md)
- [`check-liftoff-sweep-page`](check-liftoff-sweep-page-README.md)
- [`check-liftoff-timing-page`](check-liftoff-timing-page-README.md)
- [`check-linux-board-results`](check-linux-board-results-README.md)
- [`check-m1-report`](check-m1-report-README.md)
- [`check-m2-acceptance`](check-m2-acceptance-README.md)
- [`check-m2-status`](check-m2-status-README.md)
- [`check-m3-03-report`](check-m3-03-report-README.md)
- [`check-md-links`](check-md-links-README.md)
- [`check-metrics-page`](check-metrics-page-README.md)
- [`check-metrics-restore`](check-metrics-restore-README.md)
- [`check-no-board-secrets`](check-no-board-secrets-README.md)
- [`check-no-farm-ids`](check-no-farm-ids-README.md)
- [`check-no-sweep-frames`](check-no-sweep-frames-README.md)
- [`check-non-milestone`](check-non-milestone-README.md)
- [`check-notice-coverage`](check-notice-coverage-README.md)
- [`check-observed-metrics-layout`](check-observed-metrics-layout-README.md)
- [`check-photo-metadata`](check-photo-metadata-README.md)
- [`check-precompose-page`](check-precompose-page-README.md)
- [`check-prefix-deps`](check-prefix-deps-README.md)
- [`check-profile-tags`](check-profile-tags-README.md)
- [`check-readme-docs`](check-readme-docs-README.md)
- [`check-rt1170-pages`](check-rt1170-pages-README.md)
- [`check-scenario-rows`](check-scenario-rows-README.md)
- [`check-signoff`](check-signoff-README.md)
- [`check-sow-linux-quality-audit`](check-sow-linux-quality-audit-README.md)
- [`check-sow-risks`](check-sow-risks-README.md)
- [`check-sow-trace`](check-sow-trace-README.md)
- [`check-spdx`](check-spdx-README.md)
- [`check-test-data`](check-test-data-README.md)
- [`check-torizon-final`](check-torizon-final-README.md)
- [`check-trace-log`](check-trace-log-README.md)
- [`check-vkms-workflow`](check-vkms-workflow-README.md)
- [`check-vop2-afbc-cursor-page`](check-vop2-afbc-cursor-page-README.md)
- [`check-wp0-later-pages`](check-wp0-later-pages-README.md)
- [`check-wp5-claims`](check-wp5-claims-README.md)
- [`check-wp5-dates`](check-wp5-dates-README.md)
- [`check-wp5-demo-pins`](check-wp5-demo-pins-README.md)
- [`check-wp5-docs`](check-wp5-docs-README.md)
- [`check-wp5-drafts`](check-wp5-drafts-README.md)
- [`check-wp5-trial-record`](check-wp5-trial-record-README.md)
- [`check-x10-am62p-citations`](check-x10-am62p-citations-README.md)
- [`check-yakogl-r5f-ready`](check-yakogl-r5f-ready-README.md)
- [`check-zephyr-apps`](check-zephyr-apps-README.md)

## AM62P

- [`am62p-a53-producer-session`](am62p-a53-producer-session-README.md)
- [`am62p-a53-ring-summary`](am62p-a53-ring-summary-README.md)
- [`am62p-aarch64-cc`](am62p-aarch64-cc-README.md)
- [`am62p-board-info`](am62p-board-info-README.md)
- [`am62p-camera-batch`](am62p-camera-batch-README.md)
- [`am62p-console-compare`](am62p-console-compare-README.md)
- [`am62p-dss-regdump`](am62p-dss-regdump-README.md)
- [`am62p-dss-regs`](am62p-dss-regs-README.md)
- [`am62p-dss-regs-diff`](am62p-dss-regs-diff-README.md)
- [`am62p-gobit-sample`](am62p-gobit-sample-README.md)
- [`am62p-host-reference`](am62p-host-reference-README.md)
- [`am62p-m3-03-console-compare`](am62p-m3-03-console-compare-README.md)
- [`am62p-m3-03-params`](am62p-m3-03-params-README.md)
- [`am62p-m3-03-report-skeleton`](am62p-m3-03-report-skeleton-README.md)
- [`am62p-m3-shared-addr`](am62p-m3-shared-addr-README.md)
- [`am62p-matrix-facts`](am62p-matrix-facts-README.md)
- [`am62p-matrix-fill`](am62p-matrix-fill-README.md)
- [`am62p-observed-fill`](am62p-observed-fill-README.md)
- [`am62p-photo-manifest`](am62p-photo-manifest-README.md)
- [`am62p-r5f-board-report-skeleton`](am62p-r5f-board-report-skeleton-README.md)
- [`am62p-r5f-exit-session`](am62p-r5f-exit-session-README.md)
- [`am62p-r5f-pmu-calib`](am62p-r5f-pmu-calib-README.md)
- [`am62p-r5f-readiness-summary`](am62p-r5f-readiness-summary-README.md)
- [`am62p-r5f-repeat-runs`](am62p-r5f-repeat-runs-README.md)
- [`am62p-r5f-run`](am62p-r5f-run-README.md)
- [`am62p-scenes`](am62p-scenes-README.md)
- [`am62p-state-snapshot`](am62p-state-snapshot-README.md)
- [`am62p-sweep-summary`](am62p-sweep-summary-README.md)
- [`am62p-tidss-rebind`](am62p-tidss-rebind-README.md)
- [`am62p-torizon-check`](am62p-torizon-check-README.md)
- [`am62p-trace-extract`](am62p-trace-extract-README.md)

## i.MX95

- [`imx95-m7-elf-check`](imx95-m7-elf-check-README.md)
- [`imx95-m7-log`](imx95-m7-log-README.md)
- [`imx95-m7-rproc`](imx95-m7-rproc-README.md)
- [`imx95-m7-uart-capture`](imx95-m7-uart-capture-README.md)
- [`imx95-observe`](imx95-observe-README.md)
- [`imx95-observe-diff`](imx95-observe-diff-README.md)
- [`imx95-observe-summary`](imx95-observe-summary-README.md)
- [`imx95-session`](imx95-session-README.md)

## Rockchip (RK3588, RK3572 / OK3572-C, NanoPC-T6)

- [`ok3572-lease-session`](ok3572-lease-session-README.md)
- [`ok3572-session-dryrun`](ok3572-session-dryrun-README.md)
- [`ok3572-weston-lease`](ok3572-weston-lease-README.md)
- [`rk3588-session-run`](rk3588-session-run-README.md)
- [`vop2-afbc-cursor-session`](vop2-afbc-cursor-session-README.md)
- [`vop2-summary-parse`](vop2-summary-parse-README.md)

## STM32MP257

- [`ltdc-nv12-colour-expect`](ltdc-nv12-colour-expect-README.md)
- [`ltdc-picture-expect`](ltdc-picture-expect-README.md)
- [`ltdc-scale-expect`](ltdc-scale-expect-README.md)
- [`stm32mp257-session-run`](stm32mp257-session-run-README.md)
- [`stm32mp257-state-snapshot`](stm32mp257-state-snapshot-README.md)

## Raspberry Pi and reTerminal

- [`hvs-load-expect`](hvs-load-expect-README.md)
- [`vc4-hvs-session-run`](vc4-hvs-session-run-README.md)

## i.MX8M Plus and Armadillo-X2

- [`compose-latch-metrics`](compose-latch-metrics-README.md)
- [`precompose-bench-board-run`](precompose-bench-board-run-README.md)
- [`precompose-bench-runs`](precompose-bench-runs-README.md)
- [`precompose-bench-summary`](precompose-bench-summary-README.md)
- [`precompose-frame-fit`](precompose-frame-fit-README.md)
- [`x2-board-cleanup`](x2-board-cleanup-README.md)
- [`x2-console-filter`](x2-console-filter-README.md)
- [`x2-display-state`](x2-display-state-README.md)
- [`x2-scenarios-expect`](x2-scenarios-expect-README.md)
- [`x2-session`](x2-session-README.md)

## i.MX RT1170

- [`build-rt1170-apps`](build-rt1170-apps-README.md)
- [`rt1170-blend-bench-report`](rt1170-blend-bench-report-README.md)
- [`rt1170-blend-page.py`](rt1170-blend-page-README.md): drafts the dated blend-bench page from a captured console log.
- [`rt1170-blend-check-report.py`](rt1170-blend-check-report-README.md): reads a blend-check console log and reports its vector results.
- [`rt1170-vsync-report.py`](rt1170-vsync-report-README.md): frame interval figures from a vsync-probe console log.
- [`rt1170-budget-scenarios.py`](rt1170-budget-scenarios-README.md): latch-budget scenario JSON built from board logs.
- [`rt1170-bench-log-damage.py`](rt1170-bench-log-damage-README.md): damages every line of the bench logs and checks that their readers print no wrong figure.
- [`rt1170-lcdifv2-log-damage.py`](rt1170-lcdifv2-log-damage-README.md): the same for the LCDIFv2 latch-probe log and its reader.
- [`rt1170-elcdif-underflow-log-damage.py`](rt1170-elcdif-underflow-log-damage-README.md): the same for the eLCDIF underflow-probe log and its reader.
- [`rt1170-engine-producer-report.py`](rt1170-engine-producer-report-README.md): tables from engine-bench and producer-bench console logs.
- [`rt1170-blend-vs-memory.py`](rt1170-blend-vs-memory-README.md): RT1170 blend cycles per pixel next to the mem-bench cycles per word; the ratio is inferred.
- [`rt1170-latch-report.py`](rt1170-latch-report-README.md): frame period, write offsets and latch window g from latch-probe console logs.
- [`rt1170-lcdifv2-report.py`](rt1170-lcdifv2-report-README.md): checks an LCDIFv2 latch-probe console log and prints its sweep tables and the app README's cases A to C.
- [`rt1170-elcdif-underflow-report.py`](rt1170-elcdif-underflow-report-README.md): checks an eLCDIF underflow-probe console log, prints its part tables and gives the app README's reading for each part.
- [`rt1170-frame-bench-report.py`](rt1170-frame-bench-report-README.md): tables from frame-bench console logs.
- [`rt1170-clock-check.py`](rt1170-clock-check-README.md): the RT1170 core clock against host time, from a capture with `--times`.
- [`rt1170-blend-bounds.py`](rt1170-blend-bounds-README.md): checks a blend-bench log against the bounds worked out before the measurement.
- [`rt1170-frame-bounds.py`](rt1170-frame-bounds-README.md): checks frame, engine and producer bench logs against the bounds worked out before the measurement.
- [`rt1170-tcm-compare.py`](rt1170-tcm-compare-README.md): one table comparing the two tcm-bench images with the expected differences.
- [`rt1170-blend-loop-check.py`](rt1170-blend-loop-check-README.md): checks that an RT1170 build links the blend pixel loop that the bounds describe.
- [`rt1170-latch-log-damage`](rt1170-latch-log-damage-README.md): damages every line of a synthetic latch-probe log and checks that its reader prints no wrong figure, apart from the listed limits.
- [`rt1170-sync-mem-bounds.py`](rt1170-sync-mem-bounds-README.md): checks a mem-bench or sync-bench log against the bounds worked out before the measurement.

## libliftoff cross-check

- [`liftoff-apply-timing`](liftoff-apply-timing-README.md)
- [`liftoff-board-run`](liftoff-board-run-README.md)
- [`liftoff-board-sweep`](liftoff-board-sweep-README.md)
- [`liftoff-frame-variant`](liftoff-frame-variant-README.md)
- [`liftoff-real-compare`](liftoff-real-compare-README.md)
- [`liftoff-real-table`](liftoff-real-table-README.md)
- [`liftoff-report-lint`](liftoff-report-lint-README.md)
- [`liftoff-sweep-at-bound`](liftoff-sweep-at-bound-README.md)
- [`liftoff-sweep-vs-fake`](liftoff-sweep-vs-fake-README.md)

## WP5 and leases

- [`coexistence-summary`](coexistence-summary-README.md)
- [`lease-bypass-judge`](lease-bypass-judge-README.md)
- [`weston-debug-planes-parse`](weston-debug-planes-parse-README.md)
- [`weston-units-snapshot`](weston-units-snapshot-README.md)
- [`wp5-bench-package`](wp5-bench-package-README.md)
- [`wp5-trial-page-skeleton`](wp5-trial-page-skeleton-README.md)

## Board runs on any target

- [`afbc-crosscheck`](afbc-crosscheck-README.md)
- [`afbc-decode`](afbc-decode-README.md)
- [`afbc-modifier-pick`](afbc-modifier-pick-README.md)
- [`alpha-mode-expect`](alpha-mode-expect-README.md)
- [`board-compare-table`](board-compare-table-README.md)
- [`board-console-capture`](board-console-capture-README.md)
- [`board-hook-marker`](board-hook-marker-README.md)
- [`board-metrics-run`](board-metrics-run-README.md)
- [`board-regression`](board-regression-README.md)
- [`board-run-bundle`](board-run-bundle-README.md)
- [`board-scenarios`](board-scenarios-README.md)
- [`camera-check`](camera-check-README.md)
- [`fence-frame-colour`](fence-frame-colour-README.md)
- [`fence-screen-page-skeleton`](fence-screen-page-skeleton-README.md)
- [`fence-step-snap`](fence-step-snap-README.md)
- [`frame-interval-metrics`](frame-interval-metrics-README.md)
- [`kvm-snapshot`](kvm-snapshot-README.md)
- [`linux-board-preflight`](linux-board-preflight-README.md)
- [`linux-board-rerun`](linux-board-rerun-README.md)
- [`m2scene-run-summary`](m2scene-run-summary-README.md)
- [`m2scene-sampler`](m2scene-sampler-README.md)
- [`metrics-page-skeleton`](metrics-page-skeleton-README.md)
- [`metrics-summary`](metrics-summary-README.md)
- [`metrics-table`](metrics-table-README.md)
- [`out-fence-timing-summary`](out-fence-timing-summary-README.md)
- [`probe-table`](probe-table-README.md)
- [`profile-check-expect`](profile-check-expect-README.md)
- [`redact-session-logs`](redact-session-logs-README.md)
- [`redact-weston-log`](redact-weston-log-README.md)
- [`run-actionlint`](run-actionlint-README.md)
- [`run-script-tests`](run-script-tests-README.md)
- [`session-q-coverage`](session-q-coverage-README.md)
- [`zpos-probe-expect`](zpos-probe-expect-README.md)

## Builds and other tools

- [`build-libseat-aarch64`](build-libseat-aarch64-README.md)
- [`build-weston-lease-aarch64`](build-weston-lease-aarch64-README.md)
- [`build-zephyr-apps`](build-zephyr-apps-README.md)
- [`ci-vkms-kernel`](ci-vkms-kernel-README.md)
- [`compositor-proc-snapshot`](compositor-proc-snapshot-README.md)
- [`cpu-clock-context`](cpu-clock-context-README.md)
- [`cpu-governor-pin`](cpu-governor-pin-README.md)
- [`cross-aarch64`](cross-aarch64-README.md)
- [`cursor-expect`](cursor-expect-README.md)
- [`decode-modifiers`](decode-modifiers-README.md)
- [`display-guard`](display-guard-README.md)
- [`display-state`](display-state-README.md)
- [`downscale-probe-expect`](downscale-probe-expect-README.md)
- [`drm-card-select`](drm-card-select-README.md)
- [`drm-crc-parse`](drm-crc-parse-README.md)
- [`drm-dmesg-scan`](drm-dmesg-scan-README.md)
- [`drm-holders`](drm-holders-README.md)
- [`drm-info`](drm-info-README.md)
- [`drm-lease-state-snapshot`](drm-lease-state-snapshot-README.md)
- [`drm-state-assign`](drm-state-assign-README.md)
- [`drm-state-parse`](drm-state-parse-README.md)
- [`format-cut-report`](format-cut-report-README.md)
- [`harness-summary`](harness-summary-README.md)
- [`host-demo`](host-demo-README.md)
- [`in-formats-expect`](in-formats-expect-README.md)
- [`irq-snapshot`](irq-snapshot-README.md)
- [`kms-dump-diff`](kms-dump-diff-README.md)
- [`kms-sweep-expect`](kms-sweep-expect-README.md)
- [`lcdif-probe-report`](lcdif-probe-report-README.md)
- [`m2-compare-report`](m2-compare-report-README.md)
- [`m2-compare-traces`](m2-compare-traces-README.md)
- [`m2scene-expect`](m2scene-expect-README.md)
- [`m3-report-fill`](m3-report-fill-README.md)
- [`map-symbol-provider`](map-symbol-provider-README.md)
- [`measure-ffi-stack-armv7r`](measure-ffi-stack-armv7r-README.md)
- [`mode-test-expect`](mode-test-expect-README.md)
- [`modetest-planes-parse`](modetest-planes-parse-README.md)
- [`panthor-board-run`](panthor-board-run-README.md)
- [`panthor-run-summary`](panthor-run-summary-README.md)
- [`pending-probe-expect`](pending-probe-expect-README.md)
- [`picture-hook`](picture-hook-README.md)
- [`plane-count-expect`](plane-count-expect-README.md)
- [`plane-props-expect`](plane-props-expect-README.md)
- [`precomposition-budget`](precomposition-budget-README.md): pre-composition latch budget from its terms; a term not measured gives an upper bound only.
- [`precomposition-max-covered.py`](precomposition-max-covered-README.md): how many covered pixels can be blended before the next latch, as bounds.
- [`prepare-libdrm`](prepare-libdrm-README.md)
- [`prepare-zephyr`](prepare-zephyr-README.md)
- [`proc-sample`](proc-sample-README.md)
- [`recompute-board-metrics`](recompute-board-metrics-README.md)
- [`release-producer-board-run`](release-producer-board-run-README.md)
- [`release-producer-page-skeleton`](release-producer-page-skeleton-README.md)
- [`release-producer-summary`](release-producer-summary-README.md)
- [`replaced-drop-run`](replaced-drop-run-README.md)
- [`rotation-probe-expect`](rotation-probe-expect-README.md)
- [`scale-probe-expect`](scale-probe-expect-README.md)
- [`scenario-expect`](scenario-expect-README.md)
- [`scenario-report`](scenario-report-README.md)
- [`scmi-probe-expect`](scmi-probe-expect-README.md)
- [`scrub-kms-dump`](scrub-kms-dump-README.md)
- [`sm-cfg-owners`](sm-cfg-owners-README.md)
- [`still-pattern-check`](still-pattern-check-README.md)
- [`strip-photo-meta`](strip-photo-meta-README.md)
- [`sweep-summary`](sweep-summary-README.md)
- [`sweep-to-fixture`](sweep-to-fixture-README.md)
- [`trace-events`](trace-events-README.md)
- [`trace-extra-metrics`](trace-extra-metrics-README.md)
- [`trace-to-metrics`](trace-to-metrics-README.md)
- [`trial-scene-annotate`](trial-scene-annotate-README.md)
- [`trial-table-fill`](trial-table-fill-README.md)
- [`twoplane-expect`](twoplane-expect-README.md)
- [`v3d-board-run`](v3d-board-run-README.md)
- [`v3d-run-summary`](v3d-run-summary-README.md)
- [`vgem-module-guard`](vgem-module-guard-README.md)
- [`vkms-harness-test`](vkms-harness-test-README.md)
- [`vkms-vm-test`](vkms-vm-test-README.md)
- [`wp0-later-run`](wp0-later-run-README.md)
- [`wp0-later-summary`](wp0-later-summary-README.md)
- [`wp0-later-synthetic`](wp0-later-synthetic-README.md)
