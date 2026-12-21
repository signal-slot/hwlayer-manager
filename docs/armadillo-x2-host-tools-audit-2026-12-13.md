# Armadillo X2: host tools audit, 2026-12-13

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Question: could this repository's tools cause the "no connected output" stop or the KVM
"failed to capture screenshot" on the Armadillo X2 (i.MX8M Plus, imx-drm on `card1`)?

**Answer: no. Nothing in the tools explains either symptom.** No code was changed. This
page makes no M1, M2 or M3 claim. It was written on the host with no board, KVM or
device access; every statement below is from reading source or is an inference, and no
`observed` claim is made on this page.

## What was read

All of it at commit `10e1c2f4` of `main` (read from source, 2026-12-13):

- `tools/drm-harness/src/session.rs` (`pairings`, the output and connector choice around
  line 318-372), `tools/drm-harness/src/conn_names.rs`, and the `lease.rs` error at line 233.
- `crates/composition-drm/src/lib.rs` (backend connector scan, line 457).
- `scripts/drm-card-select.sh`, `scripts/board-regression.sh` (`--capture`, `picture_leg`),
  `scripts/kvm-snapshot.sh`, `scripts/picture-hook.sh`.
- The two run pages (`docs/board-regression-armadillo-x2-2026-12-11.md`,
  `docs/fences/release-producer-armadillo-x2-2026-12-13.md`), read only.

The source of the `drm` crate was not available on this host and was not read.

## Findings

### 1. Connector choice (drm-harness)

- Only `connector::State::Connected` counts. `Disconnected` and `Unknown`
  (`DRM_MODE_UNKNOWNCONNECTION`) are both skipped (`session.rs:174`, and the same test in
  `composition-drm/src/lib.rs:458`). read from source. Treating `Unknown` as not connected
  is the same choice every other probe in the repository makes, and it is the safe one: a
  connector of unknown state has no known sink to draw to. The boards' sysfs reads say
  `disconnected`, not `unknown` (see the 2026-12-11 page), so this rule is not what
  stopped the runs. inferred.
- A connected connector is dropped silently if it has no usable CRTC, or if neither the
  CRTC nor the connector has a mode (`session.rs:196-203`). In that case the harness would
  also say "no connected output", which would be misleading for a connected, mode-less
  connector. That is not this board's state (sysfs: disconnected, EDID 0 bytes, no modes,
  per the 2026-12-11 page), so it did not cause these runs. inferred. Left as it is: the
  message is a hint, not a defect that changes any result.
- The scan reads `get_connector(handle, false)`, which does not force a re-probe. Whether
  a stale cached state is possible depends on the kernel and on the `drm` crate, whose
  source was not read; the sysfs `status` read (which does probe) agreed with the harness
  on 2026-12-11, so a stale cache is not what the runs saw. inferred.
- Output order follows the CRTC pairing; without `--connector` the first output is used
  (`session.rs:333`). With two connectors only the connected ones are outputs, so on this
  board (LVDS off by `video=LVDS-1:d`) the choice is HDMI-A-1 or nothing. Index choice
  cannot fail on a two-connector card. read from source.
- `--connector` is honoured: `conn_names::pick` matches a case- and dash-insensitive
  prefix that may not cut an index (`DP-1` does not match `DP-11`), the first match is
  used, others are warned about, and no match gives `no_match_message` naming the
  connectors (`session.rs:322-326, 366-370`). `HDMI-A-1` and `LVDS-1` map to the kernel
  names (`conn_names.rs` `interface_name`). There is existing unit-test coverage in
  `conn_names.rs`. read from source.

### 2. Card selection (`drm-card-select.sh`)

It picks by `/dev/dri/by-path` link or by driver name from sysfs, never by number, skips
`cardN-<connector>` entries, and exits 3 when a driver matches more than one card. On the
X2 `card0` is `vivante` (GPU) and `card1` is `imx-drm`; the 2026-12-11 page records the
run using the by-path link `platform-display-subsystem-card` and the harness opened
`/dev/dri/card1`. The tool reached the right card. read from source; the card identity is
from the earlier page's observation of 2026-12-11, not re-observed here.

### 3. Capture path and error reporting

- The text `failed to capture screenshot` does not occur anywhere in this repository's
  scripts or source. It is the message of the KVM screenshot tool the agents used, which
  is not `kvm-snapshot.sh`. So none of the repository's capture scripts produced or
  could have produced that error on those runs. read from source (search of the tree).
- `kvm-snapshot.sh` distinguishes HTTP error (exit 3), timeout (4), not a JPEG or
  truncated (5), and other curl or login failure (6), each with its own stderr line.
  It does not turn a failure into a success or a different cause. read from source.
- `picture-hook.sh` runs the capture command with stdout and stderr discarded and logs
  `capture failed (status N)` (line ~72-77). The KVM's own message is therefore reduced
  to the exit status, which is still the KVM script's distinct code. `board-regression.sh`
  `picture_leg` carries that verdict text into the leg's reason, so a failed capture shows
  as `FAIL` with `capture failed (status N)`, not as a different cause. This is a loss of
  detail, not a mislabel; it did not apply to the X2 runs because they ran with
  `--capture none`. read from source. Not changed: it is not a defect behind the
  symptom, and `pictures.log`'s format is read by other code.
- With `--capture none` the wrapper always writes the reason `no capture path on this
  board` (`board-regression.sh:330`). On a board that has a KVM attached this is
  inaccurate, as the 2026-12-11 page already notes. That is the operator's flag choice,
  not a capture failure hidden by the tool. read from source.

### 4. Where the symptom comes from

Both stops happen on the board's own state: the kernel reports no connected connector
(the harness, the kernel-lease path in `lease.rs:233` and sysfs agree on 2026-12-11), and
with no signal there is nothing for the KVM to capture. inferred. The 2026-11-28 probe saw
HDMI-A-1 connected at 1920x1080@60 with the same tools, so the change since 2026-12-08 is
on the board or sink side, which is the diag-board item's subject.

## Fixed

Nothing: no real defect in the tools was found, so no code, script or test changed.
`#![forbid(unsafe_code)]` is untouched.

## For the planner (outside this item)

- A harness message that said "connected but no CRTC or mode" would help on other boards;
  not needed here.
- Having `picture-hook.sh` keep the capture command's last stderr line in `pictures.log`
  would keep the KVM's reason; the log format is shared, so it needs its own item.
- The regression wrapper could take an option that records "KVM attached, no frame" instead
  of the fixed `--capture none` reason.
