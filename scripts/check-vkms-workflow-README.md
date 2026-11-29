# check-vkms-workflow

Static guard for the vkms CI workflow, `.github/workflows/vkms.yml`. That
workflow runs `scripts/vkms-vm-test.sh` inside QEMU on a GitHub-hosted runner.
The guard catches edits that would quietly weaken it. It reads the file only;
it never runs the workflow and never touches a device. A vkms result is a
virtual device, never a hardware result.

## Usage

    scripts/check-vkms-workflow.sh [WORKFLOW.yml]

The default path is `.github/workflows/vkms.yml` of this repository. It uses
`grep`, `sed` and `awk` only: no YAML parser, no actionlint, no network.
Full-line comments are blanked first, so a comment never satisfies a check or
trips one.

## Checks

Each failure prints one line, `FAIL (x): <reason>`.

| Check | Requirement |
| --- | --- |
| a | a `pull_request` trigger (not `pull_request_target`) that names `main`, as `branches: [main]`, `branches: main` or a `- main` list item |
| b | a step runs `scripts/ci-vkms-kernel.sh` and a later step runs `scripts/vkms-vm-test.sh` |
| c | `VKMS_KERNEL` and `VKMS_MODULES` are each set (`NAME:` or `NAME=`) or exported |
| d | every `uses:` pins a full 40-hex commit SHA; a tag or branch fails; local `./` actions are exempt |
| e | every job has a job-level `timeout-minutes`; a step-level one does not count |
| f | `runs-on` is not `ubuntu-slim` |
| g | no `self-hosted` runner |
| h | no literal ` /tmp/` (a space, then `/tmp/`); use `$RUNNER_TEMP`. Lenient on purpose |

The checks are textual. They assume the usual two-space block layout that
GitHub examples use; they do not understand YAML anchors or flow-style jobs.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | all checks pass (`check-vkms-workflow: ok (<path>)`), or the file is absent (`SKIP: <path> not present`) |
| 1 | at least one check failed |
| 2 | usage error |

The SKIP case lets this script land before the workflow does.

## Test

    sh scripts/check-vkms-workflow.test.sh

It runs the script on the fixtures in `scripts/testdata/vkms-workflow/`:
`good.yml` must pass, and each `bad-<letter>-*.yml` must exit 1 with its own
`FAIL (<letter>)` line and no other check failing. It also covers the missing
file, a step-level timeout, a comment that must be ignored, the block-list
form of `main`, `pull_request_target`, and the default path. It needs no
network and exits 0 when every case prints `ok`.
