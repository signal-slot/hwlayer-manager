//! `drm-harness`: a minimal producer harness for composition-drm.
//!
//! Drives the engine on one output of a real DRM device, on a descriptor
//! that is DRM master, a kernel DRM lease or a lease from drm-lease-manager,
//! with buffers it allocates itself or receives from producer processes,
//! and prints one-line `key=value` records ending in
//! `VERDICT <scenario> PASS|FAIL|BLOCKED <reason>`. See the README.

#![forbid(unsafe_code)]

mod conn_names;
mod draw;
mod fence_badfd;
mod fence_caps;
mod fence_judge;
mod fence_source;
mod fences;
mod implicit_sync;
mod lease;
mod lessor;
mod modeset;
mod outfence_timing;
mod panthor_probe;
mod precompose;
mod precompose_rows;
mod producer;
mod provoke;
mod provoked_backend;
mod readiness_latch;
mod record;
mod recovery;
mod replaced_gate;
mod revoke_drain;
mod scenarios;
mod session;
mod source;
mod stats;
mod stop;
mod trace;
mod v3d_probe;
mod wire;
mod wp0_later;

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::Ordering;

use composition_drm::DriverProfile;

use crate::draw::Palette;
use crate::lease::LeaseRequest;
use crate::precompose::BlenderMode;
use crate::provoke::Provoke;
use crate::record::{blocked_line, verdict_line, Record};
use crate::recovery::Loss;
use crate::scenarios::{Outcome, MOVE_FRAMES, REVOKE_FRAMES, ROTATE_FRAMES};
use crate::session::{Options, Overlay, ProducerMode};
use crate::source::Source;
use crate::stats::Usage;

type Scenario = fn(&Options) -> Result<Outcome, String>;

/// The scenarios in the order `all` runs them: the one that never touches
/// the display first.
const SCENARIOS: [(&str, Scenario, &str); 5] = [
    (
        "combos",
        scenarios::combos,
        "layer combinations the planner and TEST_ONLY accept or refuse; nothing is shown",
    ),
    (
        "two-planes",
        scenarios::two_planes,
        "two separately allocated buffers on two hardware planes, held --seconds",
    ),
    (
        "zorder-alpha",
        scenarios::zorder_alpha,
        "swap the z-order, then plane alpha, then premultiplied pixel alpha, each held",
    ),
    (
        "move",
        scenarios::move_top,
        "move the top plane for --frames frames over an untouched bottom buffer",
    ),
    (
        "rotate",
        scenarios::rotate,
        "rotate --buffers buffers per plane for --frames frames; check release order, measure",
    ),
];

/// Scenarios that need a lease made by this process; `all` runs them last,
/// and only with `--source kernel-lease`.
const LEASE_SCENARIOS: [(&str, Scenario, &str); 1] = [(
    "revoke",
    scenarios::revoke,
    "kernel-lease only: rotate, then the lessor revokes the lease mid-rotation;\n\
     \x20               the engine must report DeviceLost once and release what was shown",
)];

/// Scenarios that change the output's mode or take the display away, and
/// the opt-in `replaced-gate`; `all` never runs them.
const MODE_SCENARIOS: [(&str, Scenario, &str); 3] = [
    (
        "modeset",
        scenarios::modeset,
        "commit on the current mode, switch to the first other mode the sink offers,\n\
         \x20               re-plan and commit for --seconds, restore the mode; BLOCKED with one mode",
    ),
    (
        "recovery",
        scenarios::recovery,
        "commit for --seconds, lose the display (--loss); the engine must report it and\n\
         \x20               hold no buffer; then a new run must latch, for --seconds",
    ),
    (
        "replaced-gate",
        scenarios::replaced_gate,
        "a frame held on a harness readiness token (no kernel fence) is withdrawn by\n\
         \x20               the engine's readiness timeout, then by a failure: dropped reason=replaced",
    ),
];

fn usage() -> String {
    let mut text = String::from(
        "drm-harness: drive composition-drm on a DRM output with two hardware planes\n\
         \n\
         Usage: drm-harness [OPTIONS] <SCENARIO>\n\
         \x20      drm-harness lessor [LESSOR OPTIONS]\n\
         \x20      drm-harness producer --device <PATH> --layer <N>\n\
         \n\
         Scenarios:\n",
    );
    for (name, _, help) in SCENARIOS
        .iter()
        .chain(LEASE_SCENARIOS.iter())
        .chain(MODE_SCENARIOS.iter())
    {
        text.push_str(&format!("  {name:<14}{help}\n"));
    }
    for (name, _, help) in wp0_later::SCENARIOS
        .iter()
        .chain(precompose_rows::SCENARIOS.iter())
    {
        text.push_str(&format!("  {name:<16}{help}\n"));
    }
    text.push_str(&format!(
        "  {:<14}all of the above but modeset and recovery, in this order (revoke\n\
         \x20               only with --source kernel-lease)\n",
        "all"
    ));
    // After `all`, which does not run them.
    for (name, help) in fences::SCENARIOS.iter() {
        text.push_str(&format!("  {name:<16}{help}\n"));
    }
    text.push_str(&format!(
        "  {:<16}the five fence scenarios above, in this order, then SUMMARY;\n\
         \x20                 not run by all\n",
        fences::GROUP
    ));
    text.push_str(&format!(
        "  {:<16}{}\n",
        readiness_latch::NAME,
        readiness_latch::HELP
    ));
    for (name, help) in implicit_sync::SCENARIOS.iter() {
        text.push_str(&format!("  {name:<18}{help}\n"));
    }
    text.push_str(&format!(
        "  {:<18}the two implicit-sync scenarios above, in this order, then\n\
         \x20                   SUMMARY; not run by all\n",
        implicit_sync::GROUP
    ));
    text.push_str(&format!(
        "\n\
         Options:\n\
         \x20 --source <SOURCE>     where the DRM descriptor comes from [default: master]:\n\
         \x20                         master        the device node, as DRM master\n\
         \x20                         kernel-lease  this process opens the device as master and\n\
         \x20                                       leases one output (DRM_IOCTL_MODE_CREATE_LEASE);\n\
         \x20                                       the engine gets the lease descriptor only\n\
         \x20                         dlm           a lease from AGL drm-lease-manager's socket\n\
         \x20                                       (or from `drm-harness lessor`), see --lease\n\
         \x20 --device <PATH>       DRM device node [default: /dev/dri/card0]; the lessor's with\n\
         \x20                       kernel-lease, the producers' with --producers external\n\
         \x20 --connector <NAME>    connector to drive, name or prefix such as LVDS or HDMI-A-1\n\
         \x20                       [default: the first connected one]; with kernel-lease, the\n\
         \x20                       connector to lease\n\
         \x20 --planes <IDS>        kernel-lease: overlay plane ids to lease, comma-separated\n\
         \x20                       [default: every overlay usable on the connector's CRTC]\n\
         \x20 --lease <NAME>        dlm: lease name, the socket <dir>/<NAME>\n\
         \x20 --dlm-dir <DIR>       dlm: socket directory [default: $DLM_RUNTIME_PATH, else\n\
         \x20                       {}]\n\
         \x20 --producers <MODE>    who allocates the buffers [default: local]:\n\
         \x20                         local     the harness, dumb buffers on its own descriptor\n\
         \x20                         external  one producer process per layer (this binary,\n\
         \x20                                   `producer`): opens --device without DRM master,\n\
         \x20                                   allocates and draws its own buffers, passes them as\n\
         \x20                                   DMA-BUF descriptors; redraws only after the harness\n\
         \x20                                   has passed on the engine's release\n\
         \x20 --early-release       with --producers external only: right after each commit returns,\n\
         \x20                       before its latch, pass each producer buffer the commit takes\n\
         \x20                       off screen back with its release fence (normally still\n\
         \x20                       unsignalled) instead of at the engine's release after the flip;\n\
         \x20                       the producer waits on the fence at once. Records: `producers\n\
         \x20                       ... early_releases=N early_release=on`, `release_fence_wait ...\n\
         \x20                       was_pending=yes|no`. A buffer without a fence then is passed\n\
         \x20                       back at the engine's release, as without the option\n\
         \x20 --precompose          two-planes, rotate, revoke, modeset and recovery only, with\n\
         \x20                       --producers local and no --provoke: the bottom layer's buffers\n\
         \x20                       are engine-writable and the layer above may be blended into\n\
         \x20                       them by the CPU when the output has too few planes\n\
         \x20                       (docs/precomposition-design.md, docs/board-scenarios.md §6); a\n\
         \x20                       `compose` record per composed commit, and the VERDICT reason\n\
         \x20                       ends with `composed N (...)` or `precompose: no composition`.\n\
         \x20                       A composed frame is not hardware composition\n\
         \x20 --blend-mode <MODE>   with --precompose only (not precompose-fill), for\n\
         \x20                       measurements: how the CPU blender writes a composed frame,\n\
         \x20                       in-place, direct, shadow-s1 or shadow-s3, the shadow\n\
         \x20                       holding the whole output. A CPU blend is not hardware\n\
         \x20                       composition. Prints a `blend_mode` record; `compose` records\n\
         \x20                       end with mode= and path= (what the blender did); the VERDICT\n\
         \x20                       reason adds the frames of each path [default: in place,\n\
         \x20                       nothing added]\n\
         \x20 --max-compositions <N>\n\
         \x20                       with --precompose (or precompose-fill) only: 1 or 2\n\
         \x20                       [default: 1]; how many compositions the engine may plan\n\
         \x20                       for one frame (Engine::set_max_compositions). The VERDICT\n\
         \x20                       reason adds `max-compositions N: 1 composition in A frames,\n\
         \x20                       2 in B frames`. CPU pre-composition, not hardware composition\n\
         \x20 --frame-records       rotate only, with or without --precompose: after each frame's\n\
         \x20                       latch print `frame_times step=rotate submission=\n\
         \x20                       commit_start_ns= commit_us= flip_clock= flip_ns=\n\
         \x20                       flip_sequence= latency_us=`. commit_start_ns and flip_ns (the\n\
         \x20                       kernel's page-flip timestamp) are CLOCK_MONOTONIC;\n\
         \x20                       flip_clock is monotonic, other or unknown\n\
         \x20                       (DRM_CAP_TIMESTAMP_MONOTONIC), and flip_ns is `-` unless it\n\
         \x20                       is monotonic. A value that is not there is `-`. With\n\
         \x20                       --precompose, commit_us includes the CPU blend, which is not\n\
         \x20                       hardware composition [default: off, nothing printed]\n\
         \x20 --overlay <KIND>      rotate only, with or without --precompose, and not with\n\
         \x20                       --producers external: layer 1 is opaque (XRGB8888) or\n\
         \x20                       premultiplied (ARGB8888, 50 % premultiplied red, its bar\n\
         \x20                       opaque white, every pixel covered). With the option the\n\
         \x20                       `step` record ends with overlay=<KIND> [default: opaque,\n\
         \x20                       no field]\n\
         \x20 --profile <PROFILE>   driver profile: generic, imx95 or imx8mp [default: generic]\n\
         \x20 --palette <NAME>      scene colours: harness or camera (below full scale, for a\n\
         \x20                       camera that clips) [default: harness]\n\
         \x20 --seconds <N>         how long to hold each picture for a camera, and the screen after the\n\
         \x20                       revocation in revoke, the commits after the switch in modeset, and\n\
         \x20                       the commits before the loss and after it in recovery\n\
         \x20                       [default: 5, at most 86400]\n\
         \x20 --frames <N>          frames for move [default: {MOVE_FRAMES}], rotate [default: {ROTATE_FRAMES}]\n\
         \x20                       and revoke, before the revocation [default: {REVOKE_FRAMES}]\n\
         \x20 --buffers <K>         buffers per plane in rotate and revoke, at least 3 [default: 3]\n\
         \x20 --loss <LOSS>         how recovery loses the display [default: master]:\n\
         \x20                         master   the engine's descriptor drops DRM master; a second\n\
         \x20                                  descriptor takes it and turns the CRTC off (ACTIVE=0)\n\
         \x20                         disable  the CRTC is turned off on the engine's descriptor\n\
         \x20 --pre-revoke-ms <N>  revoke only: after the before_revoke record, keep committing\n\
         \x20                       frames for N ms, then revoke, so a slow camera sees the planes\n\
         \x20                       [default: 0, no hold; at most 86400000]\n\
         \x20 --mode <WxH[@Hz]>    modeset only: switch to this mode, which the connector must\n\
         \x20                       advertise (progressive, not the current one), instead of the\n\
         \x20                       first other mode that passes TEST_ONLY; without @Hz the first\n\
         \x20                       refresh of that size [default: none]\n\
         \x20 --trace <FILE>        write the engine's trace to FILE, one `CETRACE` line per entry\n\
         \x20                       (docs/trace-format.md), flushed at exit, also after SIGTERM;\n\
         \x20                       a `trace lines=N failed=M` record ends the output\n\
         \x20 --provoke <TRIGGER>  make a trace event a normal run does not produce (default: none):\n\
         \x20                         latch-timeout  any scenario: the engine's latch timeout is set\n\
         \x20                                        to 100 ms and its clock moves past it once,\n\
         \x20                                        right after the first commit still\n\
         \x20                                        pending (not a modeset commit that latched\n\
         \x20                                        inside commit), so the trace has a\n\
         \x20                                        latch_timeout, then the normal latched; a\n\
         \x20                                        one-commit scenario (two-planes) has none\n\
         \x20                         pending-loss   recovery and revoke only: one more frame is\n\
         \x20                                        committed and the display lost (the master\n\
         \x20                                        revoked, in revoke) before any event is read,\n\
         \x20                                        so the engine can report dropped(device_lost);\n\
         \x20                                        if the flip wins it reports latched, and the\n\
         \x20                                        reason says which happened\n\
         \x20                         replaced       two-planes only (also within all): after the\n\
         \x20                                        hold, two frames are committed back to back\n\
         \x20                                        through the harness's backend wrapper, which\n\
         \x20                                        claims replace_pending (harness-injected);\n\
         \x20                                        the record `provoke trigger=replaced\n\
         \x20                                        outcome=..` and the reason say what the\n\
         \x20                                        backend gave: dropped_replaced,\n\
         \x20                                        commit_err_busy (EBUSY) or first_latched;\n\
         \x20                                        any of these passes\n\
         \x20                         caps-changed   two-planes only (also within all): after the\n\
         \x20                                        hold, the wrapper reports one capability\n\
         \x20                                        change (harness-injected, not from DRM; the\n\
         \x20                                        capabilities stay the same), so the trace has\n\
         \x20                                        a caps_changed; the frame is then planned and\n\
         \x20                                        committed again\n\
         \x20 --fence-source <SRC>  fence scenarios: where fences come from [default: auto]:\n\
         \x20                         auto     sw_sync if its debugfs node already exists and\n\
         \x20                                  opens (nothing is mounted or loaded), else none\n\
         \x20                         sw_sync  the same rule, asked for by name\n\
         \x20                         vgem     the vgem driver, if its card already exists\n\
         \x20                                  and opens (the module is never loaded): one\n\
         \x20                                  fence per vgem buffer, handed out as the\n\
         \x20                                  sync_file of its dma-buf; the kernel signals\n\
         \x20                                  a vgem fence itself after 10 s, so a --hold-ms\n\
         \x20                                  above 9000 makes the holding scenarios BLOCKED\n\
         \x20                         panthor  the Mali GPU, if a render node driven by panthor\n\
         \x20                                  exists, opens read-write and has syncobjs\n\
         \x20                                  (nothing is loaded): each fence is a GPU job\n\
         \x20                                  that waits for a value, released by a GPU job;\n\
         \x20                                  fence-error can use it (and v3d). The\n\
         \x20                                  kernel ends a waiting job with an error after\n\
         \x20                                  5 s, so a --hold-ms above 4000 makes the\n\
         \x20                                  holding scenarios BLOCKED\n\
         \x20                         v3d      the Raspberry Pi GPU, if a render node driven by\n\
         \x20                                  v3d exists, opens read-write, has syncobjs and\n\
         \x20                                  passes a calibration and a self-test at open\n\
         \x20                                  (nothing is loaded): each fence is a GPU job\n\
         \x20                                  whose control list holds until a CPU store\n\
         \x20                                  releases it; fence-error stalls the list (one\n\
         \x20                                  GPU reset). An unreleased job runs out by\n\
         \x20                                  itself after about 12 s, so a --hold-ms above\n\
         \x20                                  10000 makes the holding scenarios BLOCKED\n\
         \x20                         kbase-kcpu\n\
         \x20                                  the Arm kbase driver (OK3572-C), if /dev/mali0\n\
         \x20                                  exists, opens read-write, the sw_sync node opens\n\
         \x20                                  and a self-test passes at open (nothing is\n\
         \x20                                  loaded or written): each fence is a KCPU queue\n\
         \x20                                  FENCE_SIGNAL held by a FENCE_WAIT on a sw_sync\n\
         \x20                                  gate, a kernel dma_fence and not a GPU job\n\
         \x20                                  fence; fence-error cannot use it. The kernel\n\
         \x20                                  force-signals it with an error after\n\
         \x20                                  fence_signal_timeout_ms (debugfs, 10 s by\n\
         \x20                                  default), so a --hold-ms above that less\n\
         \x20                                  1000 (9000 by default) makes the holding\n\
         \x20                                  scenarios BLOCKED\n\
         \x20                         pvr-sw   the TI pvrsrvkm driver (Verdin AM62P), if a\n\
         \x20                                  render node driven by pvrsrvkm exists, opens\n\
         \x20                                  read-write, takes SRVKM_INIT{{SYNC}} and\n\
         \x20                                  FORCE_SW_ONLY and a self-test on a second\n\
         \x20                                  timeline passes at open (nothing is loaded):\n\
         \x20                                  each fence is a point of a pvrsrvkm software\n\
         \x20                                  timeline, advanced by SW_SYNC_INC, a software\n\
         \x20                                  counting fence and not a GPU job fence;\n\
         \x20                                  fence-error cannot use it. No timer ends it,\n\
         \x20                                  so --hold-ms is not capped, and closing the\n\
         \x20                                  timeline signals what is left\n\
         \x20                         galcore  the Vivante galcore driver (Armadillo-X2 NXP\n\
         \x20                                  6.4.11, STM32MP257F-DK ST 6.4.21), if\n\
         \x20                                  /dev/galcore opens read-write, its VERSION\n\
         \x20                                  matches a known ABI and a self-test on a\n\
         \x20                                  signal of its own passes at open (nothing is\n\
         \x20                                  loaded); needs root on the X2 (the node is\n\
         \x20                                  0600): each fence is the native fence of a\n\
         \x20                                  fresh user signal that the harness sets from\n\
         \x20                                  the CPU, not a GPU job fence; fence-error\n\
         \x20                                  cannot use it. No timer ends it, so --hold-ms\n\
         \x20                                  is not capped. NOT CRASH-SAFE: closing the\n\
         \x20                                  device does not signal an unset fence, so a\n\
         \x20                                  killed run leaves orphaned fences; every\n\
         \x20                                  fence is logged as `galcore_fence point=<P>\n\
         \x20                                  signal_id=<ID>`, recover with galcore-release\n\
         \x20                         none     no source: fence-hold, fence-signal, fence-error,\n\
         \x20                                  fence-timeout, implicit-hold and implicit-override\n\
         \x20                                  are BLOCKED\n\
         \x20                       a writeback connector is reported (FENCE-WRITEBACK), never used\n\
         \x20 --hold-ms <N>         fence-hold, fence-timeout, implicit-hold: how long the fence\n\
         \x20                       stays unsignalled; implicit-override: how long B may take\n\
         \x20                       to latch [default: 5000]\n\
         \x20 --hold-after-signal-ms <N>\n\
         \x20                       fence-hold: after the signal, keep frame B on screen N ms\n\
         \x20                       before tearing down [default: 0, off]. Prints step records\n\
         \x20                       label=fence-hold-frame-b-shown (B latched) and\n\
         \x20                       label=fence-hold-frame-b-hold-end (N ms later); with 0 neither\n\
         \x20                       is printed\n\
         \x20 --repeats <N>         fence-signal: repetitions [default: 20, at most 1000]\n\
         \x20 --latch-timeout-ms <BELOW>[,<ABOVE>]\n\
         \x20                       fence-timeout: the engine's latch timeout of its two runs,\n\
         \x20                       below and above --hold-ms [default: hold/2, hold*2];\n\
         \x20                       readiness-latch: its L is the first value\n\
         \x20 --frame-layers <1|2>  fence-hold, fence-signal, fence-timeout (also in fences),\n\
         \x20                       readiness-latch:\n\
         \x20                       layers per frame [default: 2, red over green and blue over\n\
         \x20                       yellow on two planes]. 1: the same picture in one\n\
         \x20                       full-screen buffer on the primary plane, which carries the\n\
         \x20                       IN_FENCE_FD, for outputs with one plane per CRTC; BLOCKED\n\
         \x20                       if frame A is not planned on the primary plane alone.\n\
         \x20                       fence-error and fence-badfd keep two layers. With 1 each\n\
         \x20                       scenario prints `fence_frame_layers scenario=<S> layers=<N>`\n\
         {}\
         \x20 -h, --help            print this help\n\
         \n\
         Trace check: drm-harness trace-check <FILE>\n\
         \x20 Parses FILE (a trace, or a log holding trace lines) strictly; prints\n\
         \x20 `TRACE <type> <count>` lines (lines hdr check validate commit commit_ok commit_err\n\
         \x20 compose latched released dropped dropped_replaced dropped_device_lost latch_timeout\n\
         \x20 device_lost caps_changed). Exit 1 on a malformed line or no trace line, 2 if unreadable.\n\
         \n\
         Pre-composition bench: drm-harness precompose-bench [OPTIONS]; see\n\
         \x20 drm-harness precompose-bench --help (PRECOMPOSE-BENCH v1 lines only)\n\
         \n\
         Fence caps: drm-harness fence-caps [--device <PATH>]\n\
         \x20 Prints `plane <id>: IN_FENCE_FD yes|no` and `crtc <id>: OUT_FENCE_PTR yes|no` for\n\
         \x20 every plane and CRTC. Reads only; needs no DRM master. Exit 1 if the device fails.\n\
         \n\
         Out-fence timing: drm-harness out-fence-timing [--device <PATH>] [--frames <N>]\n\
         \x20 Presents N frames (default 120) on the first output, one at a time; per frame\n\
         \x20 prints an `out_fence_timing` record with the CLOCK_MONOTONIC times at which the\n\
         \x20 page-flip event and the commit's OUT_FENCE_PTR sync_file became readable, and\n\
         \x20 whether the replaced buffer got its release fence. Needs DRM master. Exit 0 if\n\
         \x20 every frame was complete, 1 if not, 3 (BLOCKED) if the CRTC lists no OUT_FENCE_PTR.\n\
         \n\
         Panthor probe: drm-harness panthor-probe [OPTIONS]; see drm-harness panthor-probe --help\n\
         \n\
         V3D probe: drm-harness v3d-probe [OPTIONS]; see drm-harness v3d-probe --help\n\
         \n\
         Fence source check: drm-harness fence-source-check --fence-source <pvr-sw|galcore>\n\
         \x20       [--hold <N>] [--hold-ms <MS>]\n\
         \x20 Opens the vendor fence source the way the fence scenarios do (its self-test\n\
         \x20 runs at open) and prints the FENCE-SOURCE line and the PVR-SW-SOURCE or\n\
         \x20 GALCORE-SOURCE line with the self-test's release_ms. Opens no DRM card, takes no\n\
         \x20 DRM master, commits nothing. --hold N: then makes N fences (at most 64; galcore\n\
         \x20 prints one `galcore_fence point=<P> signal_id=<ID>` record each), prints\n\
         \x20 `fence_hold held=<N> hold_ms=<MS|until-stopped> pid=<PID>`, holds them --hold-ms\n\
         \x20 ms (without it until SIGTERM or SIGINT) and releases them. A kill -9 during the\n\
         \x20 hold leaves galcore fences for galcore-release. Ends with `fence_source_check\n\
         \x20 source=<S> held=<N> result=opened|released|not-opened|create-failed|release-failed`.\n\
         \x20 Exit 0 if the source opened (and every held fence was made and released), 1 if\n\
         \x20 not (the reason is on the FENCE-SOURCE line), 2 on a usage error.\n\
         \n\
         Galcore release: drm-harness galcore-release [--device <PATH>] --signal-id <ID>...\n\
         \x20 Orphan recovery after a killed --fence-source galcore run: opens the galcore\n\
         \x20 device (default /dev/galcore; root on the X2) and sets each signal id given\n\
         \x20 (the `galcore_fence ... signal_id=<ID>` records of the killed run's log), which\n\
         \x20 signals its fence. Only sets, never destroys. Prints one `galcore_release\n\
         \x20 signal_id=<ID> result=set|failed` line per id. Give only ids from this\n\
         \x20 harness's log: another client has its own. Exit 0 if every id was set, 1 if\n\
         \x20 one failed or the device did not open, 2 on a usage error.\n\
         \n\
         Galcore ABI probe: drm-harness galcore-abi-probe [--device <PATH>]\n\
         \x20       [--checks <LIST>] [--max-size <N>]\n\
         \x20 Read-only: opens the galcore device (default /dev/galcore; root on the X2), no\n\
         \x20 DRM card, no DRM master, commits nothing, sends only VERSION and USER_SIGNAL\n\
         \x20 CREATE/DESTROY. Prints `galcore_abi_probe check=<C> ...` lines: the VERSION\n\
         \x20 reply of each form tried (always), then the checks of LIST (default all):\n\
         \x20 refusal (ST build: the ST reply before and after the refused NXP form, with\n\
         \x20 dmesg markers), size-scan (VERSION at 64..=N bytes in 8-byte steps, N default\n\
         \x20 512, plus 376 and 384; which sizes are accepted) and hw-type (which\n\
         \x20 hardwareType answers a USER_SIGNAL CREATE/DESTROY pair). Exit 0 if the ABI is\n\
         \x20 known and every check passed, 1 if not, 2 on a usage error.\n\
         \n\
         Lessor: drm-harness lessor --lease <NAME> --dlm-dir <DIR> [--device <PATH>]\n\
         \x20       [--connector <NAME>] [--planes <IDS>] [--once]\n\
         \x20 A small leaser: opens the device as DRM master and serves <DIR>/<NAME> with\n\
         \x20 drm-lease-manager's client protocol. Each client that asks gets a fresh kernel\n\
         \x20 lease of the connector's output (descriptor passed with SCM_RIGHTS); the lease\n\
         \x20 is revoked when the client releases it or disconnects. --once: exit after the\n\
         \x20 first client. Use it with --source dlm --lease <NAME> --dlm-dir <DIR>.\n\
         \n\
         Producer: started by the harness with --producers external, one per layer, its\n\
         socket on standard input; not meant to be run by hand.\n\
         \n\
         Output: one record per line, `kind key=value ...`; each scenario ends with\n\
         `VERDICT <scenario> PASS|FAIL|BLOCKED <reason>`. The exit status is 0 only if\n\
         every scenario run passed, 1 if one failed, 3 if none failed but one was\n\
         BLOCKED (it could not run here, such as modeset on a sink with one mode).\n",
        wire::DLM_DEFAULT_RUNTIME_PATH,
        readiness_latch::OPTION_HELP,
    ));
    text
}

/// What the command line asks for.
enum Command {
    Help,
    Run(Box<Options>, String, Option<PathBuf>),
    /// A fence scenario, an implicit-sync scenario or their groups
    /// (`fences`, `implicit`), with the device to probe.
    Fences(
        Box<Options>,
        fences::FenceOptions,
        PathBuf,
        String,
        Option<PathBuf>,
    ),
    /// `readiness-latch` (F5), with its readiness timeouts.
    ReadinessLatch(
        Box<Options>,
        fences::FenceOptions,
        readiness_latch::Timeouts,
        PathBuf,
        Option<PathBuf>,
    ),
    TraceCheck(PathBuf),
    FenceCaps(PathBuf),
    OutFenceTiming(PathBuf, u32),
    Lessor(lessor::LessorOptions),
    Producer {
        device: PathBuf,
        layer: u32,
        early_release: bool,
    },
}

fn plane_list(text: &str) -> Result<Vec<u32>, String> {
    text.split(',')
        .filter(|s| !s.is_empty())
        .map(|s| {
            s.trim()
                .parse::<u32>()
                .map_err(|_| format!("--planes: not a plane id: {s}"))
        })
        .collect()
}

/// Scenarios that can apply `--provoke pending-loss`.
fn pending_loss_scenario(scenario: &str) -> bool {
    matches!(scenario, "recovery" | "revoke" | "all")
}

/// Scenarios that can apply `--provoke replaced` and `--provoke
/// caps-changed` (`all` applies them in `two-planes`).
fn wrapper_provoke_scenario(scenario: &str) -> bool {
    matches!(scenario, "two-planes" | "all")
}

fn parse(args: &[String]) -> Result<Command, String> {
    let (mode, args) = match args.first().map(String::as_str) {
        Some("lessor") => ("lessor", &args[1..]),
        Some("producer") => ("producer", &args[1..]),
        Some("trace-check") => ("trace-check", &args[1..]),
        Some("fence-caps") => ("fence-caps", &args[1..]),
        Some("out-fence-timing") => ("out-fence-timing", &args[1..]),
        _ => ("run", args),
    };
    let mut device = PathBuf::from("/dev/dri/card0");
    let mut connector = None;
    let mut profile = DriverProfile::Generic;
    let mut seconds = 5;
    let mut frames = None;
    let mut buffers = 3;
    let mut source = "master".to_string();
    let mut planes = None;
    let mut lease_name = None;
    let mut dlm_dir = None;
    let mut producers = "local".to_string();
    let mut loss = Loss::default();
    let mut provoke = Provoke::default();
    let mut pre_revoke_ms = 0;
    let mut target_mode = None;
    let mut once = false;
    let mut early_release = false;
    let mut precompose = false;
    let mut max_compositions = 1;
    let mut frame_records = false;
    let mut overlay = None;
    let mut blend_mode = None;
    let mut palette = Palette::HARNESS;
    let mut trace = None;
    let mut check_file = None;
    let mut layer = None;
    let mut scenario = None;
    let mut fence_source = None;
    let mut hold_ms = None;
    let mut hold_after = None;
    let mut repeats = None;
    let mut latch = None;
    let mut readiness = None;
    let mut frame_layers = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let (key, inline) = match arg.split_once('=') {
            Some((k, v)) if k.starts_with("--") => (k, Some(v.to_string())),
            _ => (arg.as_str(), None),
        };
        let mut value = |name: &str| {
            match inline.clone() {
                Some(text) => Ok(text),
                // The next word is the value, unless it is another option.
                None => match iter.next() {
                    Some(next) if !next.starts_with("--") => Ok(next.clone()),
                    _ => Err(format!("{name} needs a value")),
                },
            }
        };
        let number = |name: &str, text: String| {
            text.parse::<u64>()
                .map_err(|_| format!("{name}: not a number: {text}"))
        };
        match key {
            "-h" | "--help" => return Ok(Command::Help),
            "--device" => device = PathBuf::from(value(key)?),
            "--connector" => connector = Some(value(key)?),
            "--planes" => planes = Some(plane_list(&value(key)?)?),
            "--lease" => lease_name = Some(value(key)?),
            "--dlm-dir" => dlm_dir = Some(PathBuf::from(value(key)?)),
            "--once" if mode == "lessor" => once = true,
            "--early-release" if mode == "run" || mode == "producer" => {
                if inline.is_some() {
                    return Err("--early-release takes no value".into());
                }
                early_release = true;
            }
            "--precompose" if mode == "run" => {
                if inline.is_some() {
                    return Err("--precompose takes no value".into());
                }
                precompose = true;
            }
            "--max-compositions" if mode == "run" => {
                max_compositions = precompose_rows::parse_max_compositions(&value(key)?)?
            }
            "--frame-records" if mode == "run" => {
                if inline.is_some() {
                    return Err("--frame-records takes no value".into());
                }
                frame_records = true;
            }
            "--overlay" if mode == "run" => overlay = Some(Overlay::parse(&value(key)?)?),
            "--blend-mode" if mode == "run" => blend_mode = Some(BlenderMode::parse(&value(key)?)?),
            "--layer" if mode == "producer" => {
                let n = number(key, value(key)?)?;
                layer = Some(u32::try_from(n).map_err(|_| "--layer: too large".to_string())?);
            }
            "--trace" if mode == "run" => trace = Some(PathBuf::from(value(key)?)),
            "--source" => source = value(key)?,
            "--producers" => producers = value(key)?,
            "--loss" => loss = Loss::parse(&value(key)?)?,
            "--pre-revoke-ms" => {
                pre_revoke_ms = number(key, value(key)?)?;
                if pre_revoke_ms > stop::MAX_SECONDS * 1000 {
                    return Err(format!(
                        "--pre-revoke-ms: at most {}",
                        stop::MAX_SECONDS * 1000
                    ));
                }
            }
            "--mode" if mode == "run" => {
                target_mode = Some(modeset::ModeRequest::parse(&value(key)?)?)
            }
            "--provoke" => provoke = Provoke::parse(&value(key)?)?,
            "--fence-source" if mode == "run" => {
                fence_source = Some(fence_source::Requested::parse(&value(key)?)?)
            }
            "--hold-ms" if mode == "run" => hold_ms = Some(number(key, value(key)?)?),
            "--hold-after-signal-ms" if mode == "run" => {
                hold_after = Some(number(key, value(key)?)?)
            }
            "--repeats" if mode == "run" => {
                let n = number(key, value(key)?)?;
                repeats = Some(u32::try_from(n).unwrap_or(u32::MAX));
            }
            "--latch-timeout-ms" if mode == "run" => {
                latch = Some(fences::parse_latch(&value(key)?)?)
            }
            "--frame-layers" if mode == "run" => {
                frame_layers = Some(fences::FrameLayers::parse(&value(key)?)?)
            }
            "--readiness-timeout-ms" if mode == "run" => {
                readiness = Some(readiness_latch::parse_flag(&value(key)?)?)
            }
            "--profile" => {
                profile = match value(key)?.as_str() {
                    "generic" => DriverProfile::Generic,
                    "imx95" => DriverProfile::Imx95Dpu,
                    "imx8mp" => DriverProfile::Imx8mpLcdifv3,
                    other => return Err(format!("--profile: unknown profile {other}")),
                }
            }
            "--palette" if mode == "run" => {
                let name = value(key)?;
                palette = Palette::by_name(&name).ok_or_else(|| {
                    format!(
                        "--palette: unknown palette {name} (valid: {})",
                        Palette::NAMES.join(", ")
                    )
                })?;
            }
            "--seconds" => {
                seconds = number(key, value(key)?)?;
                if seconds > stop::MAX_SECONDS {
                    return Err(format!("--seconds: at most {}", stop::MAX_SECONDS));
                }
            }
            "--frames" => {
                let n = number(key, value(key)?)?;
                frames = Some(u32::try_from(n).map_err(|_| "--frames: too large".to_string())?);
            }
            "--buffers" => {
                let n = number(key, value(key)?)?;
                if !(3..=16).contains(&n) {
                    return Err("--buffers: must be between 3 and 16".into());
                }
                buffers = n as u32;
            }
            other if other.starts_with('-') => return Err(format!("unknown option {other}")),
            other => {
                if mode == "trace-check" {
                    if check_file.replace(PathBuf::from(other)).is_some() {
                        return Err("trace-check: give one file".into());
                    }
                    continue;
                }
                if mode != "run" {
                    return Err(format!("{mode}: unexpected argument {other}"));
                }
                if scenario.replace(other.to_string()).is_some() {
                    return Err("give one scenario".into());
                }
            }
        }
    }
    let request = LeaseRequest {
        device: device.clone(),
        connector: connector.clone(),
        overlays: planes.clone(),
    };
    match mode {
        "trace-check" => {
            let file = check_file.ok_or("trace-check: give the file to check")?;
            return Ok(Command::TraceCheck(file));
        }
        "fence-caps" => return Ok(Command::FenceCaps(device)),
        "out-fence-timing" => {
            let frames = frames.unwrap_or(outfence_timing::DEFAULT_FRAMES);
            if !(1..=outfence_timing::MAX_FRAMES).contains(&frames) {
                return Err(format!(
                    "out-fence-timing: --frames must be between 1 and {}",
                    outfence_timing::MAX_FRAMES
                ));
            }
            return Ok(Command::OutFenceTiming(device, frames));
        }
        "producer" => {
            let layer = layer.ok_or("producer: --layer is required")?;
            return Ok(Command::Producer {
                device,
                layer,
                early_release,
            });
        }
        "lessor" => {
            let name = lease_name.ok_or("lessor: --lease is required")?;
            let dir = dlm_dir.ok_or("lessor: --dlm-dir is required")?;
            return Ok(Command::Lessor(lessor::LessorOptions {
                request,
                socket: wire::dlm_socket_path(Some(&dir), &name),
                once,
            }));
        }
        _ => {}
    }
    let source = match source.as_str() {
        "master" => Source::Master {
            device: device.clone(),
        },
        "kernel-lease" => Source::KernelLease(request),
        "dlm" => {
            let name = lease_name.ok_or("--source dlm needs --lease <NAME>")?;
            Source::Dlm {
                socket: wire::dlm_socket_path(dlm_dir.as_deref(), &name),
            }
        }
        other => return Err(format!("--source: unknown source {other}")),
    };
    if planes.is_some() && !matches!(source, Source::KernelLease(_)) {
        return Err("--planes is for --source kernel-lease".into());
    }
    let fence_device = match &source {
        Source::Master { device } => device.clone(),
        Source::KernelLease(request) => request.device.clone(),
        Source::Dlm { .. } => device.clone(),
    };
    let producers = match producers.as_str() {
        "local" => ProducerMode::Local,
        "external" => ProducerMode::External { device },
        other => return Err(format!("--producers: unknown mode {other}")),
    };
    if early_release && !matches!(producers, ProducerMode::External { .. }) {
        return Err("--early-release is for --producers external only".into());
    }
    let scenario = scenario.ok_or("no scenario given")?;
    let known = SCENARIOS
        .iter()
        .chain(LEASE_SCENARIOS.iter())
        .chain(MODE_SCENARIOS.iter())
        .chain(wp0_later::SCENARIOS.iter())
        .chain(precompose_rows::SCENARIOS.iter())
        .any(|(name, _, _)| *name == scenario);
    let fenced = fences::is_fence_scenario(&scenario)
        || implicit_sync::is_implicit_scenario(&scenario)
        || readiness_latch::is_scenario(&scenario);
    if readiness.is_some() && !readiness_latch::is_scenario(&scenario) {
        return Err(format!(
            "--readiness-timeout-ms is for readiness-latch, not {scenario}"
        ));
    }
    if scenario != "all" && !known && !fenced {
        return Err(format!("unknown scenario {scenario}"));
    }
    if frame_layers.is_some()
        && !fences::is_fence_scenario(&scenario)
        && !readiness_latch::is_scenario(&scenario)
    {
        return Err(format!(
            "--frame-layers is for fence-hold, fence-signal, fence-timeout, fences and \
             readiness-latch, not {scenario}"
        ));
    }
    if !fenced {
        for (given, option) in [
            (fence_source.is_some(), "--fence-source"),
            (hold_ms.is_some(), "--hold-ms"),
            (hold_after.is_some(), "--hold-after-signal-ms"),
            (repeats.is_some(), "--repeats"),
            (latch.is_some(), "--latch-timeout-ms"),
        ] {
            if given {
                return Err(format!(
                    "{option} is for the fence scenarios, not {scenario}"
                ));
            }
        }
    } else {
        if provoke != Provoke::Off {
            return Err(format!(
                "--provoke is not for the fence scenarios ({scenario})"
            ));
        }
        if matches!(producers, ProducerMode::External { .. }) {
            return Err(format!(
                "--producers external is not for the fence scenarios ({scenario})"
            ));
        }
    }
    if provoke == Provoke::PendingLoss && !pending_loss_scenario(&scenario) {
        return Err(format!(
            "--provoke pending-loss is for the recovery and revoke scenarios, not {scenario}"
        ));
    }
    if matches!(provoke, Provoke::Replaced | Provoke::CapsChanged)
        && !wrapper_provoke_scenario(&scenario)
    {
        let name = if provoke == Provoke::Replaced {
            "replaced"
        } else {
            "caps-changed"
        };
        return Err(format!(
            "--provoke {name} is for the two-planes scenario, not {scenario}"
        ));
    }
    if target_mode.is_some() && scenario != "modeset" {
        return Err(format!(
            "--mode is for the modeset scenario, not {scenario}"
        ));
    }
    if frame_records && scenario != "rotate" {
        return Err(format!(
            "--frame-records is for the rotate scenario, not {scenario}"
        ));
    }
    if overlay.is_some() {
        if scenario != "rotate" {
            return Err(format!(
                "--overlay is for the rotate scenario, not {scenario}"
            ));
        }
        if matches!(producers, ProducerMode::External { .. }) {
            return Err("--overlay is not for --producers external".into());
        }
    }
    // Before precompose-fill sets `precompose`: it does not take the option.
    if blend_mode.is_some() && (!precompose || precompose_rows::is_scenario(&scenario)) {
        return Err(format!(
            "--blend-mode is for --precompose runs of {}",
            precompose::SCENARIOS.join(", ")
        ));
    }
    precompose_rows::check_options(&scenario, precompose, max_compositions, &producers, provoke)?;
    if precompose_rows::is_scenario(&scenario) {
        // The fill row is a `--precompose` row of its own.
        precompose = true;
    } else if precompose {
        precompose::check_options(&scenario, &producers, provoke)?;
    }
    let options = Box::new(Options {
        source,
        connector,
        profile,
        seconds,
        frames,
        buffers,
        producers,
        loss,
        provoke,
        pre_revoke_ms,
        target_mode,
        early_release,
        palette,
        precompose,
        max_compositions,
        frame_records,
        overlay,
        blend_mode,
    });
    if fenced {
        let fence_options = fences::FenceOptions::new(
            fence_source.unwrap_or(fence_source::Requested::Auto),
            hold_ms.unwrap_or(fences::HOLD_MS),
            repeats.unwrap_or(fences::REPEATS),
            latch.unwrap_or((None, None)),
        )?
        .with_hold_after_signal_ms(hold_after.unwrap_or(0))?
        .with_frame_layers(frame_layers.unwrap_or_default());
        if readiness_latch::is_scenario(&scenario) {
            let timeouts = readiness_latch::Timeouts::new(
                fence_options.hold_ms,
                fence_options.latch_below_ms,
                readiness,
            )?;
            return Ok(Command::ReadinessLatch(
                options,
                fence_options,
                timeouts,
                fence_device,
                trace,
            ));
        }
        return Ok(Command::Fences(
            options,
            fence_options,
            fence_device,
            scenario,
            trace,
        ));
    }
    Ok(Command::Run(options, scenario, trace))
}

/// What a stop (SIGTERM, SIGINT) adds to the reason of a scenario that had
/// made its checks and was ending its hold.
const STOPPED_NOTE: &str = "stopped by SIGTERM or SIGINT during the hold, buffers released";

/// The reason of a scenario that a stop cut off before its checks were made.
const CUT_OFF_REASON: &str = "stopped by SIGTERM or SIGINT before the checks were made";

/// How a scenario ended.
#[derive(Debug, PartialEq)]
enum End {
    /// It ran to its checks: whether they passed, why, and whether a stop
    /// ended its hold.
    Done(bool, String, bool),
    /// It could not run here, and why.
    Blocked(String),
    /// It stopped with an error.
    Failed(String),
    /// A stop ended it before its checks were made.
    CutOff,
}

/// Classifies a scenario's result. Only the stop's own error is a cut-off;
/// any other error stays what it was, even if a signal came meanwhile.
fn end_of(result: Result<Outcome, String>) -> End {
    match result {
        Ok(outcome) if outcome.blocked => End::Blocked(outcome.reason),
        Ok(outcome) => End::Done(outcome.pass, outcome.reason, outcome.stopped),
        Err(error) if error == stop::STOPPED => End::CutOff,
        Err(error) => End::Failed(error),
    }
}

fn run(options: &Options, scenario: &str, args: &[String]) -> ExitCode {
    Record::new("harness")
        .field("version", env!("CARGO_PKG_VERSION"))
        .field("scenario", scenario)
        .field("args", args.join(" "))
        .emit();
    let lease_scenarios: &[(&str, Scenario, &str)] =
        if matches!(options.source, Source::KernelLease(_)) || scenario != "all" {
            &LEASE_SCENARIOS
        } else {
            &[]
        };
    let mode_scenarios: &[(&str, Scenario, &str)] = if scenario == "all" {
        &[]
    } else {
        &MODE_SCENARIOS
    };
    let wp0_scenarios: &[(&str, Scenario, &str)] = if scenario == "all" {
        &[]
    } else {
        &wp0_later::SCENARIOS
    };
    let precompose_rows: &[(&str, Scenario, &str)] = if scenario == "all" {
        &[]
    } else {
        &precompose_rows::SCENARIOS
    };
    let mut passed = 0;
    let mut failed = 0;
    let mut blocked = 0;
    for (name, run, _) in SCENARIOS
        .iter()
        .chain(lease_scenarios.iter())
        .chain(mode_scenarios.iter())
        .chain(wp0_scenarios.iter())
        .chain(precompose_rows.iter())
    {
        if scenario != "all" && scenario != *name {
            continue;
        }
        trace::flush();
        let problems_before = producer::PROBLEMS.load(Ordering::Relaxed);
        let usage = Usage::now();
        if options.precompose {
            precompose::reset();
            precompose_rows::reset();
        }
        let mut stopped = false;
        let mut was_blocked = false;
        let (mut pass, mut reason) = match end_of(run(options)) {
            End::Blocked(reason) => {
                was_blocked = true;
                (false, reason)
            }
            End::Done(pass, reason, was_stopped) => {
                stopped = was_stopped;
                if was_stopped {
                    (pass, format!("{reason}; {STOPPED_NOTE}"))
                } else {
                    (pass, reason)
                }
            }
            End::Failed(error) => {
                Record::new("error")
                    .field("scenario", name)
                    .field("message", &error)
                    .emit();
                (false, error)
            }
            End::CutOff => {
                // The session ended with the scenario, so its buffers are
                // released, but the checks were not made: that is no PASS.
                stopped = true;
                scenarios::print_resources(name, &usage);
                (false, CUT_OFF_REASON.to_string())
            }
        };
        if options.precompose {
            let note = precompose::verdict_note(options.blend_mode);
            reason = format!("{reason}; {note}");
            if options.max_compositions > 1 {
                let note = precompose_rows::verdict_note(options.max_compositions);
                reason = format!("{reason}; {note}");
            }
        }
        // The session, and with it the producers, ended with the scenario.
        let problems = producer::PROBLEMS.load(Ordering::Relaxed) - problems_before;
        if problems > 0 {
            pass = false;
            reason = format!("{reason}; producers reported {problems} problems");
        }
        if was_blocked && problems == 0 {
            println!("{}", blocked_line(name, &reason));
            blocked += 1;
        } else {
            println!("{}", verdict_line(name, pass, &reason));
            if pass {
                passed += 1;
            } else {
                failed += 1;
            }
        }
        if stopped {
            // No further scenario after a stop.
            break;
        }
    }
    if scenario == "all" {
        Record::new("SUMMARY")
            .field("passed", passed)
            .field("failed", failed)
            .field("blocked", blocked)
            .emit();
    }
    exit_status(failed, blocked)
}

/// 0 if every scenario run passed, 1 if one failed, 3 if none failed but
/// one was BLOCKED.
fn exit_status(failed: u32, blocked: u32) -> ExitCode {
    if failed > 0 {
        ExitCode::FAILURE
    } else if blocked > 0 {
        ExitCode::from(3)
    } else {
        ExitCode::SUCCESS
    }
}

/// What `drm-harness galcore-release` was asked for.
#[derive(Debug, PartialEq, Eq)]
struct GalcoreRelease {
    device: PathBuf,
    ids: Vec<i32>,
}

/// Parses the arguments after `galcore-release`: `[--device <PATH>]
/// --signal-id <ID>...` (`--signal-id` takes every following value up to
/// the next option, and may be repeated). `Ok(None)` for `--help`.
fn parse_galcore_release(args: &[String]) -> Result<Option<GalcoreRelease>, String> {
    let mut device = PathBuf::from(composition_fd::galcore::DEV_GALCORE);
    let mut ids = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => return Ok(None),
            "--device" => {
                i += 1;
                let path = args
                    .get(i)
                    .ok_or("galcore-release: --device needs a path")?;
                device = PathBuf::from(path);
            }
            "--signal-id" => {
                let start = ids.len();
                while let Some(value) = args
                    .get(i + 1)
                    .filter(|v| !v.starts_with("--") && v.as_str() != "-h")
                {
                    let id = value.parse::<i32>().map_err(|_| {
                        format!("galcore-release: --signal-id: not a signal id: {value}")
                    })?;
                    ids.push(id);
                    i += 1;
                }
                if ids.len() == start {
                    return Err("galcore-release: --signal-id needs at least one id".to_string());
                }
            }
            other => return Err(format!("galcore-release: unknown argument '{other}'")),
        }
        i += 1;
    }
    if ids.is_empty() {
        return Err("galcore-release: --signal-id <ID>... is required".to_string());
    }
    Ok(Some(GalcoreRelease { device, ids }))
}

/// The usage of `galcore-release`.
fn galcore_release_usage() -> &'static str {
    "Usage: drm-harness galcore-release [--device <PATH>] --signal-id <ID>...\n\
     \n\
     Sets each galcore user signal ID (from the `galcore_fence` records of a killed\n\
     --fence-source galcore run), which signals its fence. Only sets, never destroys.\n\
     \x20 --device <PATH>      the galcore device [default: /dev/galcore]\n\
     \x20 --signal-id <ID>...  the ids to set, in order; may be repeated\n\
     Exit 0 if every id was set, 1 if one failed or the device did not open, 2 on a\n\
     usage error.\n"
}

/// The exit status of `galcore-release`: 0 if every id was set, 1 if not.
fn galcore_release_status(all_set: bool) -> ExitCode {
    if all_set {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// `drm-harness galcore-release`: [`fence_source::run_galcore_release`] on
/// the real device.
fn galcore_release_main(args: &[String]) -> ExitCode {
    let release = match parse_galcore_release(args) {
        Ok(Some(release)) => release,
        Ok(None) => {
            print!("{}", galcore_release_usage());
            return ExitCode::SUCCESS;
        }
        Err(message) => {
            eprintln!("drm-harness: {message}\n");
            eprint!("{}", galcore_release_usage());
            return ExitCode::from(2);
        }
    };
    let all_set = fence_source::run_galcore_release(
        &release.device,
        &release.ids,
        |path| {
            composition_fd::galcore::Galcore::open(path).inspect_err(|e| {
                eprintln!("drm-harness: galcore-release: {}: {e}", path.display());
            })
        },
        &mut |line| println!("{line}"),
    );
    galcore_release_status(all_set)
}

/// Parses the arguments after `galcore-abi-probe`: `[--device <PATH>]
/// [--checks <LIST>] [--max-size <N>]`. `Ok(None)` for `--help`.
fn parse_galcore_abi_probe(
    args: &[String],
) -> Result<Option<fence_source::GalcoreAbiProbe>, String> {
    let mut probe = fence_source::GalcoreAbiProbe {
        device: PathBuf::from(composition_fd::galcore::DEV_GALCORE),
        checks: fence_source::GalcoreProbeChecks::ALL,
        max_size: fence_source::GALCORE_SCAN_DEFAULT_MAX,
    };
    let mut i = 0;
    while i < args.len() {
        let value = |name: &str| {
            args.get(i + 1)
                .ok_or(format!("galcore-abi-probe: {name} needs a value"))
        };
        match args[i].as_str() {
            "-h" | "--help" => return Ok(None),
            "--device" => probe.device = PathBuf::from(value("--device")?),
            "--checks" => {
                probe.checks = fence_source::GalcoreProbeChecks::parse(value("--checks")?)?
            }
            "--max-size" => {
                let text = value("--max-size")?;
                let max = text.parse::<usize>().ok().filter(|n| {
                    (fence_source::GALCORE_SCAN_MIN..=composition_fd::galcore::VERSION_MAX_SIZE)
                        .contains(n)
                        && n % fence_source::GALCORE_SCAN_STEP == 0
                });
                probe.max_size = max.ok_or(format!(
                    "galcore-abi-probe: --max-size: expected a multiple of {} from {} to {}, got '{text}'",
                    fence_source::GALCORE_SCAN_STEP,
                    fence_source::GALCORE_SCAN_MIN,
                    composition_fd::galcore::VERSION_MAX_SIZE
                ))?;
            }
            other => return Err(format!("galcore-abi-probe: unknown argument '{other}'")),
        }
        i += 2;
    }
    Ok(Some(probe))
}

/// The usage of `galcore-abi-probe`.
fn galcore_abi_probe_usage() -> &'static str {
    "Usage: drm-harness galcore-abi-probe [--device <PATH>] [--checks <LIST>] [--max-size <N>]\n\
     \n\
     Read-only galcore uAPI probe: sends only VERSION and USER_SIGNAL CREATE/DESTROY\n\
     (every created signal is destroyed); no GPU command, no native fence, no debugfs,\n\
     no DRM card or master. The VERSION probe (NXP form, then the ST form only if the\n\
     NXP form was refused) always runs; an unknown ABI ends the probe.\n\
     \x20 --device <PATH>   the galcore device [default: /dev/galcore]\n\
     \x20 --checks <LIST>   comma-separated refusal, size-scan, hw-type or all\n\
     \x20                   [default: all]\n\
     \x20 --max-size <N>    last size of the VERSION size scan, a multiple of 8 from 64 to\n\
     \x20                   4096 [default: 512]; 376 and 384 are always scanned\n\
     Exit 0 if the ABI is known and every check passed, 1 if not, 2 on a usage error.\n"
}

/// `drm-harness galcore-abi-probe`: [`fence_source::run_galcore_abi_probe`]
/// on the real device, opened without any probe.
fn galcore_abi_probe_main(args: &[String]) -> ExitCode {
    let probe = match parse_galcore_abi_probe(args) {
        Ok(Some(probe)) => probe,
        Ok(None) => {
            print!("{}", galcore_abi_probe_usage());
            return ExitCode::SUCCESS;
        }
        Err(message) => {
            eprintln!("drm-harness: {message}\n");
            eprint!("{}", galcore_abi_probe_usage());
            return ExitCode::from(2);
        }
    };
    let ok = fence_source::run_galcore_abi_probe(
        &probe,
        |path| {
            composition_fd::galcore::Device::open(path).inspect_err(|e| {
                eprintln!("drm-harness: galcore-abi-probe: {}: {e}", path.display());
            })
        },
        &mut |line| println!("{line}"),
    );
    galcore_release_status(ok)
}

/// The usage of `fence-source-check`.
fn fence_source_check_usage() -> &'static str {
    "Usage: drm-harness fence-source-check --fence-source <pvr-sw|galcore> [--hold <N>]\n\
     \x20      [--hold-ms <MS>]\n\
     \n\
     Opens the vendor fence source as the fence scenarios do (self-test at open) and\n\
     prints its FENCE-SOURCE and PVR-SW-SOURCE / GALCORE-SOURCE lines. No DRM card is\n\
     opened and nothing is committed.\n\
     \x20 --fence-source <S>   pvr-sw or galcore (no other source is accepted)\n\
     \x20 --hold <N>           make N fences (1 to 64), hold them, then release them\n\
     \x20 --hold-ms <MS>       with --hold: how long to hold [default: until SIGTERM or\n\
     \x20                      SIGINT]\n\
     Exit 0 if the source opened (and every held fence was made and released), 1 if\n\
     not, 2 on a usage error.\n"
}

/// The exit status of `fence-source-check`: 0 if it went through, 1 if not.
fn fence_source_check_status(ok: bool) -> ExitCode {
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// `drm-harness fence-source-check`: [`fences::run_check`] with the fence
/// scenarios' opener, printing each line and flushing standard output
/// before the hold (so a `kill -9` during it loses no record).
fn fence_source_check_main(args: &[String]) -> ExitCode {
    let options = match fences::parse_check(args) {
        Ok(Some(options)) => options,
        Ok(None) => {
            print!("{}", fence_source_check_usage());
            return ExitCode::SUCCESS;
        }
        Err(message) => {
            eprintln!("drm-harness: {message}\n");
            eprint!("{}", fence_source_check_usage());
            return ExitCode::from(2);
        }
    };
    if options.hold.is_some() {
        if let Err(error) = stop::install() {
            eprintln!("drm-harness fence-source-check: cannot handle SIGTERM: {error}");
        }
    }
    Record::new("harness")
        .field("version", env!("CARGO_PKG_VERSION"))
        .field("scenario", "fence-source-check")
        .field("args", args.join(" "))
        .emit();
    let ok = fences::run_check(
        &options,
        // pvr-sw and galcore never read /proc/mounts.
        |requested| fences::open_source(requested, ""),
        |hold_ms| {
            use std::io::Write;
            let _ = std::io::stdout().flush();
            fences::check_wait(hold_ms, &stop::requested);
        },
        &mut |line| println!("{line}"),
    );
    fence_source_check_status(ok)
}

/// Ends the trace and prints its `trace` record, if `--trace` was given.
fn finish_trace() {
    if let Some((lines, failed)) = trace::finish() {
        Record::new("trace")
            .field("lines", lines)
            .field("failed", failed)
            .emit();
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("panthor-probe") {
        return panthor_probe::main(&args[1..]);
    }
    if args.first().map(String::as_str) == Some("v3d-probe") {
        return v3d_probe::main(&args[1..]);
    }
    if args.first().map(String::as_str) == Some("galcore-release") {
        return galcore_release_main(&args[1..]);
    }
    if args.first().map(String::as_str) == Some("galcore-abi-probe") {
        return galcore_abi_probe_main(&args[1..]);
    }
    if args.first().map(String::as_str) == Some("fence-source-check") {
        return fence_source_check_main(&args[1..]);
    }
    if args.first().map(String::as_str) == Some("precompose-bench") {
        return precompose::bench_main(&args[1..]);
    }
    let command = match parse(&args) {
        Ok(command) => command,
        Err(message) => {
            eprintln!("drm-harness: {message}\n");
            eprint!("{}", usage());
            return ExitCode::from(2);
        }
    };
    match command {
        Command::Help => {
            print!("{}", usage());
            ExitCode::SUCCESS
        }
        Command::Run(options, scenario, trace_file) => {
            if let Err(error) = stop::install() {
                eprintln!("drm-harness: cannot handle SIGTERM: {error}");
            }
            if let Some(path) = &trace_file {
                if let Err(error) = trace::enable(path) {
                    eprintln!("drm-harness: {error}");
                    return ExitCode::from(2);
                }
            }
            let status = run(&options, &scenario, &args);
            finish_trace();
            status
        }
        Command::Fences(options, fence_options, device, scenario, trace_file) => {
            if let Err(error) = stop::install() {
                eprintln!("drm-harness: cannot handle SIGTERM: {error}");
            }
            if let Some(path) = &trace_file {
                if let Err(error) = trace::enable(path) {
                    eprintln!("drm-harness: {error}");
                    return ExitCode::from(2);
                }
            }
            Record::new("harness")
                .field("version", env!("CARGO_PKG_VERSION"))
                .field("scenario", &scenario)
                .field("args", args.join(" "))
                .emit();
            let (passed, failed, blocked) = if implicit_sync::is_implicit_scenario(&scenario) {
                implicit_sync::run(&options, &fence_options, &device, &scenario)
            } else {
                fences::run(&options, &fence_options, &device, &scenario)
            };
            trace::flush();
            if scenario == fences::GROUP || scenario == implicit_sync::GROUP {
                Record::new("SUMMARY")
                    .field("passed", passed)
                    .field("failed", failed)
                    .field("blocked", blocked)
                    .emit();
            }
            finish_trace();
            exit_status(failed, blocked)
        }
        Command::ReadinessLatch(options, fence_options, timeouts, device, trace_file) => {
            match readiness_latch::main(
                &options,
                &fence_options,
                &timeouts,
                &device,
                trace_file.as_deref(),
                &args,
            ) {
                Ok((_, failed, blocked)) => {
                    finish_trace();
                    exit_status(failed, blocked)
                }
                Err(message) => {
                    eprintln!("drm-harness: {message}");
                    ExitCode::from(2)
                }
            }
        }
        Command::TraceCheck(path) => trace::check_file(&path),
        Command::FenceCaps(device) => match fence_caps::probe(&device) {
            Ok(topology) => {
                for line in fence_caps::lines(&fence_caps::caps(&topology)) {
                    println!("{line}");
                }
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("drm-harness fence-caps: {}: {error}", device.display());
                ExitCode::FAILURE
            }
        },
        Command::OutFenceTiming(device, frames) => {
            if let Err(error) = stop::install() {
                eprintln!("drm-harness out-fence-timing: signal handler: {error}");
                return ExitCode::FAILURE;
            }
            match outfence_timing::run(&device, frames) {
                Ok(outfence_timing::Outcome::Pass) => ExitCode::SUCCESS,
                Ok(outfence_timing::Outcome::Fail) => ExitCode::FAILURE,
                Ok(outfence_timing::Outcome::Blocked) => ExitCode::from(3),
                Err(error) => {
                    eprintln!(
                        "drm-harness out-fence-timing: {}: {error}",
                        device.display()
                    );
                    ExitCode::FAILURE
                }
            }
        }
        Command::Lessor(options) => match lessor::run_lessor(&options) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("drm-harness lessor: {error}");
                ExitCode::FAILURE
            }
        },
        Command::Producer {
            device,
            layer,
            early_release,
        } => match producer::run_producer(&device, layer, early_release) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("drm-harness producer {layer}: {error}");
                ExitCode::FAILURE
            }
        },
    }
}

// provenance: synthetic
// No recorded board data: the command lines, device paths, connector
// names, plane and signal ids below are made up for the tests. The board
// names in this file are only words in help and comment text.
#[cfg(test)]
mod tests {
    use super::*;

    fn args(text: &str) -> Vec<String> {
        text.split_whitespace().map(String::from).collect()
    }

    fn options(text: &str) -> (Options, String) {
        match parse(&args(text)).unwrap() {
            Command::Run(options, scenario, _) => (*options, scenario),
            _ => panic!("not a run: {text}"),
        }
    }

    #[test]
    fn out_fence_timing_parses_device_and_frames() {
        match parse(&args(
            "out-fence-timing --device /dev/dri/card1 --frames 30",
        ))
        .unwrap()
        {
            Command::OutFenceTiming(device, frames) => {
                assert_eq!(device, PathBuf::from("/dev/dri/card1"));
                assert_eq!(frames, 30);
            }
            _ => panic!("not out-fence-timing"),
        }
        match parse(&args("out-fence-timing")).unwrap() {
            Command::OutFenceTiming(_, frames) => {
                assert_eq!(frames, outfence_timing::DEFAULT_FRAMES)
            }
            _ => panic!("not out-fence-timing"),
        }
        assert!(parse(&args("out-fence-timing --frames 0")).is_err());
        assert!(parse(&args("out-fence-timing extra")).is_err());
    }

    #[test]
    fn profile_imx8mp_parses() {
        let (o, _) = options("--profile imx8mp two-planes");
        assert_eq!(o.profile, DriverProfile::Imx8mpLcdifv3);
        assert!(parse(&args("--profile nope two-planes")).is_err());
    }

    #[test]
    fn sources_parse() {
        let (o, scenario) = options("two-planes");
        assert_eq!(scenario, "two-planes");
        assert!(matches!(o.source, Source::Master { .. }));
        assert!(matches!(o.producers, ProducerMode::Local));

        let (o, _) = options("--source kernel-lease --connector LVDS --planes 31,32 revoke");
        match o.source {
            Source::KernelLease(r) => {
                assert_eq!(r.overlays, Some(vec![31, 32]));
                assert_eq!(r.connector.as_deref(), Some("LVDS"));
            }
            other => panic!("{other:?}"),
        }

        let (o, _) = options("--source=dlm --lease card0-LVDS-1 --dlm-dir /run/dlm rotate");
        match o.source {
            Source::Dlm { socket } => assert_eq!(socket, PathBuf::from("/run/dlm/card0-LVDS-1")),
            other => panic!("{other:?}"),
        }

        let (o, _) = options("--producers external --device /dev/dri/card1 all");
        match o.producers {
            ProducerMode::External { device } => {
                assert_eq!(device, PathBuf::from("/dev/dri/card1"))
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn trace_options_parse() {
        match parse(&args("--trace /x/t.log two-planes")).unwrap() {
            Command::Run(_, scenario, trace) => {
                assert_eq!(scenario, "two-planes");
                assert_eq!(trace, Some(PathBuf::from("/x/t.log")));
            }
            _ => panic!("not a run"),
        }
        match parse(&args("two-planes")).unwrap() {
            Command::Run(_, _, trace) => assert_eq!(trace, None),
            _ => panic!("not a run"),
        }
        match parse(&args("trace-check /x/t.log")).unwrap() {
            Command::TraceCheck(p) => assert_eq!(p, PathBuf::from("/x/t.log")),
            _ => panic!("not a trace-check"),
        }
        for bad in [
            "trace-check",
            "trace-check a b",
            "lessor --trace x --lease l --dlm-dir d",
        ] {
            assert!(parse(&args(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn bad_combinations_are_refused() {
        for bad in [
            "--source dlm rotate",
            "--source nope rotate",
            "--planes 31 rotate",
            "--producers remote rotate",
            "--source kernel-lease --planes 31,x revoke",
            "frobnicate",
        ] {
            assert!(parse(&args(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn an_option_does_not_swallow_the_next_option() {
        for bad in [
            "--connector --seconds 5 revoke",
            "--seconds --frames 3 revoke",
            "revoke --connector",
        ] {
            assert!(parse(&args(bad)).is_err(), "{bad}");
        }
        let (o, _) = options("--connector=HDMI-A-1 --seconds 7 two-planes");
        assert_eq!(o.connector.as_deref(), Some("HDMI-A-1"));
        assert_eq!(o.seconds, 7);
    }

    #[test]
    fn absurd_seconds_are_refused_not_a_panic() {
        assert!(parse(&args("--seconds 18446744073709551615 revoke")).is_err());
        assert!(parse(&args("--seconds 86400 revoke")).is_ok());
    }

    #[test]
    fn precompose_parses_for_the_a_rows_only() {
        for scenario in precompose::SCENARIOS {
            let (o, _) = options(scenario);
            assert!(!o.precompose, "{scenario}");
            let (o, _) = options(&format!("--precompose {scenario}"));
            assert!(o.precompose, "{scenario}");
        }
        let (o, _) = options("--source kernel-lease --precompose --frames 60 revoke");
        assert!(o.precompose);
        for bad in [
            "--precompose combos",
            "--precompose all",
            "--precompose move",
            "--precompose fence-hold",
            "--precompose=yes two-planes",
            "--precompose --producers external rotate",
            "--precompose --provoke latch-timeout rotate",
            "--precompose --provoke pending-loss recovery",
            "trace-check --precompose f",
        ] {
            assert!(parse(&args(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn frame_records_parses_for_rotate_only_and_is_off_by_default() {
        for text in ["rotate", "--precompose rotate", "all", "two-planes"] {
            assert!(!options(text).0.frame_records, "{text}");
        }
        let (o, _) = options("--frame-records rotate");
        assert!(o.frame_records && !o.precompose);
        let (o, _) = options("--precompose --frame-records --frames 30 rotate");
        assert!(o.frame_records && o.precompose);
        assert_eq!(o.frames, Some(30));
        for bad in [
            "--frame-records all",
            "--frame-records two-planes",
            "--frame-records revoke",
            "--frame-records precompose-fill",
            "--frame-records fence-hold",
            "--frame-records=yes rotate",
            "trace-check --frame-records f",
            "lessor --lease x --dlm-dir d --frame-records",
        ] {
            assert!(parse(&args(bad)).is_err(), "{bad}");
        }
        assert!(usage().contains("--frame-records"));
    }

    #[test]
    fn overlay_parses_for_rotate_only_and_is_off_by_default() {
        for text in ["rotate", "--precompose rotate", "all", "two-planes"] {
            assert_eq!(options(text).0.overlay, None, "{text}");
        }
        let (o, _) = options("--overlay opaque rotate");
        assert_eq!(o.overlay, Some(Overlay::Opaque));
        assert!(!o.precompose);
        let (o, _) = options("--precompose --overlay=premultiplied --frames 30 rotate");
        assert_eq!(o.overlay, Some(Overlay::Premultiplied));
        assert!(o.precompose);
        assert_eq!(o.frames, Some(30));
        for bad in [
            "--overlay premultiplied all",
            "--overlay premultiplied two-planes",
            "--overlay opaque revoke",
            "--overlay premultiplied precompose-fill",
            "--overlay premultiplied fence-hold",
            "--overlay coverage rotate",
            "--overlay rotate",
            "--overlay= rotate",
            "--overlay premultiplied --producers external rotate",
            "--overlay opaque --producers external rotate",
            "trace-check --overlay premultiplied f",
            "lessor --lease x --dlm-dir d --overlay premultiplied",
        ] {
            assert!(parse(&args(bad)).is_err(), "{bad}");
        }
        assert!(usage().contains("--overlay"));
    }

    #[test]
    fn blend_mode_parses_with_precompose_only_and_is_off_by_default() {
        for text in ["rotate", "--precompose rotate", "precompose-fill"] {
            assert_eq!(options(text).0.blend_mode, None, "{text}");
        }
        for name in ["in-place", "direct", "shadow-s1", "shadow-s3"] {
            for scenario in precompose::SCENARIOS {
                let (o, _) = options(&format!("--blend-mode {name} --precompose {scenario}"));
                assert_eq!(o.blend_mode.map(BlenderMode::name), Some(name));
            }
        }
        let (o, _) = options("--precompose --blend-mode=shadow-s3 rotate");
        assert_eq!(o.blend_mode, Some(BlenderMode::ShadowS3));
        for bad in [
            "--blend-mode direct rotate",
            "--blend-mode direct all",
            "--blend-mode direct precompose-fill",
            "--precompose --blend-mode direct precompose-fill",
            "--precompose --blend-mode direct move",
            "--precompose --blend-mode shadow rotate",
            "--precompose --blend-mode rotate",
            "--precompose --blend-mode= rotate",
            "trace-check --blend-mode direct f",
            "lessor --lease x --dlm-dir d --blend-mode direct",
        ] {
            assert!(parse(&args(bad)).is_err(), "{bad}");
        }
        assert!(usage().contains("--blend-mode"));
    }

    #[test]
    fn max_compositions_parses_with_precompose_only() {
        let (o, _) = options("--precompose rotate");
        assert_eq!(o.max_compositions, 1);
        for scenario in precompose::SCENARIOS {
            let (o, _) = options(&format!("--precompose --max-compositions 2 {scenario}"));
            assert_eq!(o.max_compositions, 2, "{scenario}");
            assert!(o.precompose, "{scenario}");
        }
        let (o, _) = options("--max-compositions=2 --precompose two-planes");
        assert_eq!(o.max_compositions, 2);
        let (o, _) = options("--precompose --max-compositions 1 two-planes");
        assert_eq!(o.max_compositions, 1);
        let (o, _) = options("--max-compositions 2 precompose-fill");
        assert_eq!(o.max_compositions, 2);
        for bad in [
            "--max-compositions 2 two-planes",
            "--max-compositions 2 rotate",
            "--max-compositions 2 all",
            "--precompose --max-compositions 0 rotate",
            "--precompose --max-compositions 3 rotate",
            "--precompose --max-compositions two rotate",
            "--precompose --max-compositions rotate",
            "--precompose --max-compositions 2 move",
            "--precompose --max-compositions 2 all",
            "--max-compositions 2 fence-hold",
            "lessor --lease x --dlm-dir /tmp --max-compositions 2",
        ] {
            assert!(parse(&args(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn precompose_fill_implies_precompose_and_is_not_in_all() {
        let (o, scenario) = options("precompose-fill");
        assert_eq!(scenario, "precompose-fill");
        assert!(o.precompose);
        assert_eq!(o.max_compositions, 1);
        let (o, _) = options("--precompose --frames 30 precompose-fill");
        assert!(o.precompose);
        assert_eq!(o.frames, Some(30));
        let (o, _) = options("--source kernel-lease --planes= precompose-fill");
        assert!(o.precompose);
        for bad in [
            "--producers external precompose-fill",
            "--provoke latch-timeout precompose-fill",
            "--provoke replaced precompose-fill",
            "--precompose --precompose-fill",
        ] {
            assert!(parse(&args(bad)).is_err(), "{bad}");
        }
        assert!(!SCENARIOS
            .iter()
            .chain(LEASE_SCENARIOS.iter())
            .any(|(name, _, _)| precompose_rows::is_scenario(name)));
        assert!(usage().contains("precompose-fill"));
        assert!(usage().contains("--max-compositions"));
    }

    #[test]
    fn early_release_parses_with_external_producers_only() {
        let (o, _) = options("--producers external rotate");
        assert!(!o.early_release);
        let (o, _) = options("--producers external --early-release rotate");
        assert!(o.early_release);
        let (o, _) = options("--early-release --producers=external --buffers 3 rotate");
        assert!(o.early_release);
        for bad in [
            "--early-release rotate",
            "--producers local --early-release rotate",
            "--early-release fence-hold",
            "--producers external --early-release fence-hold",
            "--early-release=yes --producers external rotate",
        ] {
            assert!(parse(&args(bad)).is_err(), "{bad}");
        }
        match parse(&args(
            "producer --device /dev/dri/card0 --layer 1 --early-release",
        ))
        .unwrap()
        {
            Command::Producer { early_release, .. } => assert!(early_release),
            _ => panic!("not a producer"),
        }
        match parse(&args("producer --device /dev/dri/card0 --layer 1")).unwrap() {
            Command::Producer { early_release, .. } => assert!(!early_release),
            _ => panic!("not a producer"),
        }
        assert!(usage().contains("--early-release"));
    }

    #[test]
    fn subcommands_parse() {
        match parse(&args("producer --device /dev/dri/card0 --layer 2")).unwrap() {
            Command::Producer { layer, .. } => assert_eq!(layer, 2),
            _ => panic!(),
        }
        assert!(parse(&args("producer --device /dev/dri/card0")).is_err());
        match parse(&args(
            "lessor --lease l --dlm-dir /run/x --connector LVDS --once",
        ))
        .unwrap()
        {
            Command::Lessor(o) => {
                assert_eq!(o.socket, PathBuf::from("/run/x/l"));
                assert!(o.once);
            }
            _ => panic!(),
        }
        assert!(parse(&args("lessor --lease l")).is_err());
        assert!(parse(&args("lessor --dlm-dir /x --lease l rotate")).is_err());
    }

    #[test]
    fn a_stop_never_turns_a_failure_into_a_pass() {
        // A scenario that found a failure and was then stopped in its hold.
        let failed = Outcome {
            pass: false,
            reason: "no event".into(),
            stopped: true,
            blocked: false,
        };
        assert_eq!(
            end_of(Ok(failed)),
            End::Done(false, "no event".into(), true)
        );
        // A stop before the checks is its own end, never a pass.
        assert_eq!(end_of(Err(stop::STOPPED.into())), End::CutOff);
        // An error that raced with the signal keeps its text.
        assert_eq!(
            end_of(Err("poll: EINTR".into())),
            End::Failed("poll: EINTR".into())
        );
        let line = verdict_line("revoke", false, CUT_OFF_REASON);
        assert!(line.starts_with("VERDICT revoke FAIL stopped by SIGTERM"));
    }

    #[test]
    fn modeset_parses_with_its_options() {
        let (o, scenario) = options("--connector HDMI-A-1 --seconds 30 modeset");
        assert_eq!(scenario, "modeset");
        assert_eq!(o.seconds, 30);
        assert_eq!(o.connector.as_deref(), Some("HDMI-A-1"));
        assert!(matches!(o.source, Source::Master { .. }));
        let (o, scenario) = options("--source=kernel-lease --seconds=2 modeset");
        assert_eq!(scenario, "modeset");
        assert!(matches!(o.source, Source::KernelLease(_)));
        assert_eq!(o.seconds, 2);
        for bad in [
            "modeset two-planes",
            "--seconds modeset",
            "modeset --seconds",
        ] {
            assert!(parse(&args(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn all_never_runs_modeset() {
        assert!(MODE_SCENARIOS.iter().any(|(name, _, _)| *name == "modeset"));
        assert!(!SCENARIOS
            .iter()
            .chain(LEASE_SCENARIOS.iter())
            .any(|(name, _, _)| *name == "modeset"));
    }

    #[test]
    fn recovery_parses_with_its_loss() {
        let (o, scenario) = options("--seconds 25 recovery");
        assert_eq!(scenario, "recovery");
        assert_eq!(o.loss, Loss::Master);
        assert_eq!(o.seconds, 25);
        assert!(matches!(o.source, Source::Master { .. }));
        let (o, _) = options("--loss disable --connector HDMI-A-1 recovery");
        assert_eq!(o.loss, Loss::Disable);
        let (o, _) = options("--loss=master recovery");
        assert_eq!(o.loss, Loss::Master);
        for bad in [
            "--loss unplug recovery",
            "--loss recovery",
            "recovery --loss",
            "recovery modeset",
        ] {
            assert!(parse(&args(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn provoke_is_off_by_default_and_parses_its_triggers() {
        assert_eq!(options("two-planes").0.provoke, Provoke::Off);
        assert_eq!(options("recovery").0.provoke, Provoke::Off);
        let (o, _) = options("--provoke latch-timeout two-planes");
        assert_eq!(o.provoke, Provoke::LatchTimeout);
        let (o, _) = options("--provoke=pending-loss recovery");
        assert_eq!(o.provoke, Provoke::PendingLoss);
        let (o, _) = options("--provoke pending-loss revoke");
        assert_eq!(o.provoke, Provoke::PendingLoss);
        let (o, _) = options("--provoke pending-loss all");
        assert_eq!(o.provoke, Provoke::PendingLoss);
        let (o, _) = options("--provoke replaced two-planes");
        assert_eq!(o.provoke, Provoke::Replaced);
        let (o, _) = options("--provoke=caps-changed two-planes");
        assert_eq!(o.provoke, Provoke::CapsChanged);
        let (o, _) = options("--provoke caps-changed all");
        assert_eq!(o.provoke, Provoke::CapsChanged);
        for bad in [
            "--provoke caps-changed recovery",
            "--provoke replaced revoke",
            "--provoke replaced modeset",
            "--provoke recovery",
            "--provoke pending-loss two-planes",
        ] {
            assert!(parse(&args(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn help_lists_provoke() {
        let text = usage();
        assert!(text.contains("--provoke <TRIGGER>"));
        assert!(text.contains("latch-timeout") && text.contains("pending-loss"));
        assert!(text.contains("replaced") && text.contains("caps-changed"));
    }

    #[test]
    fn all_never_runs_a_fence_scenario() {
        for (fence, _) in fences::SCENARIOS {
            assert!(!SCENARIOS
                .iter()
                .chain(LEASE_SCENARIOS.iter())
                .chain(MODE_SCENARIOS.iter())
                .chain(wp0_later::SCENARIOS.iter())
                .any(|(name, _, _)| *name == fence));
        }
        assert!(matches!(parse(&args("all")).unwrap(), Command::Run(..)));
    }

    #[test]
    fn implicit_scenarios_parse_as_a_fence_run() {
        for name in ["implicit-hold", "implicit-override", "implicit"] {
            match parse(&args(&format!(
                "--device /dev/dri/card1 --fence-source none --hold-ms 800 {name}"
            )))
            .unwrap()
            {
                Command::Fences(_, fo, device, scenario, _) => {
                    assert_eq!(scenario, name);
                    assert_eq!(device, PathBuf::from("/dev/dri/card1"));
                    assert_eq!(fo.requested, fence_source::Requested::None);
                    assert_eq!(fo.hold_ms, 800);
                }
                _ => panic!("{name}: not a fence run"),
            }
        }
        for (name, _) in implicit_sync::SCENARIOS {
            assert!(!SCENARIOS
                .iter()
                .chain(LEASE_SCENARIOS.iter())
                .chain(MODE_SCENARIOS.iter())
                .chain(wp0_later::SCENARIOS.iter())
                .any(|(n, _, _)| *n == name));
        }
        assert!(parse(&args("--provoke latch-timeout implicit-hold")).is_err());
    }

    #[test]
    fn fence_scenarios_parse_with_their_options() {
        match parse(&args(
            "--fence-source none --hold-ms 2000 --repeats 3 --latch-timeout-ms 500,4500 fences",
        ))
        .unwrap()
        {
            Command::Fences(_, fo, device, scenario, _) => {
                assert_eq!(scenario, "fences");
                assert_eq!(device, PathBuf::from("/dev/dri/card0"));
                assert_eq!(fo.requested, fence_source::Requested::None);
                assert_eq!((fo.hold_ms, fo.repeats), (2000, 3));
                assert_eq!((fo.latch_below_ms, fo.latch_above_ms), (500, 4500));
            }
            _ => panic!("not a fence run"),
        }
        match parse(&args("--device /dev/dri/card1 fence-badfd")).unwrap() {
            Command::Fences(_, fo, device, _, _) => {
                assert_eq!(fo, fences::FenceOptions::default());
                assert_eq!(device, PathBuf::from("/dev/dri/card1"));
            }
            _ => panic!("not a fence run"),
        }
    }

    #[test]
    fn vgem_fence_source_parses_for_fences_and_implicit() {
        for name in ["fences", "fence-hold", "implicit-hold", "implicit"] {
            match parse(&args(&format!("--fence-source vgem --hold-ms 8000 {name}"))).unwrap() {
                Command::Fences(_, fo, _, scenario, _) => {
                    assert_eq!(scenario, name);
                    assert_eq!(fo.requested, fence_source::Requested::Vgem);
                    assert_eq!(fo.hold_ms, 8000);
                }
                _ => panic!("{name}: not a fence run"),
            }
        }
        assert!(parse(&args("--fence-source vgem two-planes")).is_err());
        assert!(parse(&args("--fence-source vgem0 fences")).is_err());
    }

    #[test]
    fn panthor_fence_source_parses_for_fences_and_implicit() {
        for name in [
            "fences",
            "fence-error",
            "implicit-hold",
            "implicit-override",
        ] {
            match parse(&args(&format!(
                "--fence-source panthor --hold-ms 3000 {name}"
            )))
            .unwrap()
            {
                Command::Fences(_, fo, _, scenario, _) => {
                    assert_eq!(scenario, name);
                    assert_eq!(fo.requested, fence_source::Requested::Panthor);
                    assert_eq!(fo.hold_ms, 3000);
                }
                _ => panic!("{name}: not a fence run"),
            }
        }
        assert!(parse(&args("--fence-source panthor two-planes")).is_err());
        assert!(usage().contains("panthor"));
    }

    #[test]
    fn v3d_fence_source_parses_for_fences_and_implicit() {
        for name in [
            "fences",
            "fence-error",
            "implicit-hold",
            "implicit-override",
        ] {
            match parse(&args(&format!("--fence-source v3d --hold-ms 5000 {name}"))).unwrap() {
                Command::Fences(_, fo, _, scenario, _) => {
                    assert_eq!(scenario, name);
                    assert_eq!(fo.requested, fence_source::Requested::V3d);
                    assert_eq!(fo.hold_ms, 5000);
                }
                _ => panic!("{name}: not a fence run"),
            }
        }
        assert!(parse(&args("--fence-source v3d two-planes")).is_err());
        assert!(usage().contains("v3d      the Raspberry Pi GPU"));
        assert!(usage().contains("drm-harness v3d-probe"));
    }

    #[test]
    fn kbase_kcpu_fence_source_parses_for_fences_and_implicit() {
        for name in [
            "fences",
            "fence-hold",
            "fence-error",
            "implicit-hold",
            "implicit-override",
        ] {
            match parse(&args(&format!(
                "--fence-source kbase-kcpu --hold-ms 8000 {name}"
            )))
            .unwrap()
            {
                Command::Fences(_, fo, _, scenario, _) => {
                    assert_eq!(scenario, name);
                    assert_eq!(fo.requested, fence_source::Requested::KbaseKcpu);
                    assert_eq!(fo.hold_ms, 8000);
                }
                _ => panic!("{name}: not a fence run"),
            }
        }
        // Refused with a scenario that takes no fence, as the other sources.
        let Err(e) = parse(&args("--fence-source kbase-kcpu two-planes")) else {
            panic!("--fence-source kbase-kcpu must be refused with two-planes");
        };
        assert!(
            e.contains("--fence-source is for the fence scenarios"),
            "{e}"
        );
        assert!(parse(&args("--fence-source kbase fences")).is_err());
        assert!(parse(&args("--fence-source kbase_kcpu fences")).is_err());
        assert!(usage().contains("kbase-kcpu\n"));
        assert!(usage().contains("not a GPU job"));
    }

    #[test]
    fn pvr_sw_fence_source_parses_for_fences_and_implicit() {
        for name in [
            "fences",
            "fence-hold",
            "fence-signal",
            "fence-error",
            "fence-timeout",
            "implicit-hold",
            "implicit-override",
        ] {
            match parse(&args(&format!(
                "--fence-source pvr-sw --hold-ms 20000 {name}"
            )))
            .unwrap()
            {
                Command::Fences(_, fo, _, scenario, _) => {
                    assert_eq!(scenario, name);
                    assert_eq!(fo.requested, fence_source::Requested::PvrSw);
                    assert_eq!(fo.hold_ms, 20000);
                }
                _ => panic!("{name}: not a fence run"),
            }
        }
        // Refused with a scenario that takes no fence, as the other sources.
        let Err(e) = parse(&args("--fence-source pvr-sw two-planes")) else {
            panic!("--fence-source pvr-sw must be refused with two-planes");
        };
        assert!(
            e.contains("--fence-source is for the fence scenarios"),
            "{e}"
        );
        for bad in ["pvr", "pvr_sw", "pvrsw", "PVR-SW", "pvr-sw-sync"] {
            let Err(e) = parse(&args(&format!("--fence-source {bad} fences"))) else {
                panic!("--fence-source {bad} must be refused");
            };
            assert!(e.contains("kbase-kcpu, pvr-sw, galcore or none"), "{e}");
        }
        assert!(usage().contains("pvr-sw   the TI pvrsrvkm driver"));
        assert!(usage().contains("software\n"));
        assert!(usage().contains("counting fence and not a GPU job fence"));
    }

    #[test]
    fn galcore_fence_source_parses_for_fences_and_implicit() {
        for name in [
            "fences",
            "fence-hold",
            "fence-signal",
            "fence-error",
            "fence-timeout",
            "implicit-hold",
            "implicit-override",
        ] {
            match parse(&args(&format!(
                "--fence-source galcore --hold-ms 20000 {name}"
            )))
            .unwrap()
            {
                Command::Fences(_, fo, _, scenario, _) => {
                    assert_eq!(scenario, name);
                    assert_eq!(fo.requested, fence_source::Requested::Galcore);
                    assert_eq!(fo.hold_ms, 20000);
                }
                _ => panic!("{name}: not a fence run"),
            }
        }
        let Err(e) = parse(&args("--fence-source galcore two-planes")) else {
            panic!("--fence-source galcore must be refused with two-planes");
        };
        assert!(
            e.contains("--fence-source is for the fence scenarios"),
            "{e}"
        );
        for bad in ["Galcore", "gal-core", "vivante", "galcore-nxp"] {
            let Err(e) = parse(&args(&format!("--fence-source {bad} fences"))) else {
                panic!("--fence-source {bad} must be refused");
            };
            assert!(e.contains("pvr-sw, galcore or none"), "{e}");
        }
        let text = usage();
        assert!(text.contains("galcore  the Vivante galcore driver"));
        assert!(text.contains("needs root on the X2"));
        assert!(text.contains("not a GPU job fence"));
        assert!(text.contains("NOT CRASH-SAFE"));
        assert!(text.contains("recover with galcore-release"));
        assert!(text.contains("drm-harness galcore-release [--device <PATH>] --signal-id <ID>..."));
    }

    fn release(text: &str) -> Result<Option<GalcoreRelease>, String> {
        parse_galcore_release(&args(text))
    }

    #[test]
    fn galcore_release_parses_ids_and_the_device() {
        assert_eq!(
            release("--signal-id 3").unwrap(),
            Some(GalcoreRelease {
                device: PathBuf::from("/dev/galcore"),
                ids: vec![3],
            })
        );
        assert_eq!(
            release("--signal-id 3 4 5 --device /dev/gc --signal-id 9").unwrap(),
            Some(GalcoreRelease {
                device: PathBuf::from("/dev/gc"),
                ids: vec![3, 4, 5, 9],
            })
        );
        assert_eq!(release("--help").unwrap(), None);
        assert_eq!(release("--signal-id 1 -h").unwrap(), None);
        for (bad, message) in [
            ("", "--signal-id <ID>... is required"),
            ("--device /dev/galcore", "--signal-id <ID>... is required"),
            ("--signal-id", "--signal-id needs at least one id"),
            (
                "--signal-id --device /x",
                "--signal-id needs at least one id",
            ),
            ("--signal-id 3 x", "--signal-id: not a signal id: x"),
            ("--signal-id 99999999999", "not a signal id: 99999999999"),
            ("--device", "--device needs a path"),
            ("--signal-id 3 --destroy", "unknown argument '--destroy'"),
        ] {
            let e = release(bad).unwrap_err();
            assert!(e.starts_with("galcore-release: "), "{bad}: {e}");
            assert!(e.contains(message), "{bad}: {e}");
        }
        assert!(galcore_release_usage().contains("never destroys"));
    }

    #[test]
    fn galcore_release_exit_codes() {
        use fence_source::fake_galcore::{self, Sim};
        assert_eq!(galcore_release_status(true), ExitCode::SUCCESS);
        assert_eq!(galcore_release_status(false), ExitCode::FAILURE);
        // Through the runner with the fake driver.
        let sim = fake_galcore::new(Sim {
            fail_set: vec![2],
            ..Sim::default()
        });
        // Signals 1 and 2 of another client (the killed holder).
        let holder = fake_galcore::open(&sim);
        for _ in 0..2 {
            let id = fence_source::GalcoreDevice::create_signal(&holder).unwrap();
            let _ = fence_source::GalcoreDevice::native_fence(&holder, id).unwrap();
        }
        let run = |ids: &[i32]| {
            galcore_release_status(fence_source::run_galcore_release(
                std::path::Path::new("/dev/galcore"),
                ids,
                |_| Ok(fake_galcore::open(&sim)),
                &mut |_| {},
            ))
        };
        assert_eq!(run(&[1]), ExitCode::SUCCESS);
        assert_eq!(run(&[1, 2]), ExitCode::FAILURE);
        // The real device at a path that does not exist.
        assert_eq!(
            galcore_release_main(&args("--device /nonexistent/galcore --signal-id 1")),
            ExitCode::FAILURE
        );
        assert_eq!(
            galcore_release_main(&args("--signal-id")),
            ExitCode::from(2)
        );
        assert_eq!(galcore_release_main(&args("--help")), ExitCode::SUCCESS);
    }

    fn abi_probe(text: &str) -> Result<Option<fence_source::GalcoreAbiProbe>, String> {
        parse_galcore_abi_probe(&args(text))
    }

    #[test]
    fn galcore_abi_probe_parses_its_options() {
        use fence_source::{GalcoreAbiProbe, GalcoreProbeChecks};
        assert_eq!(
            abi_probe("").unwrap(),
            Some(GalcoreAbiProbe {
                device: PathBuf::from("/dev/galcore"),
                checks: GalcoreProbeChecks::ALL,
                max_size: 512,
            })
        );
        assert_eq!(
            abi_probe("--device /dev/gc --checks refusal,hw-type --max-size 1024").unwrap(),
            Some(GalcoreAbiProbe {
                device: PathBuf::from("/dev/gc"),
                checks: GalcoreProbeChecks {
                    refusal: true,
                    size_scan: false,
                    hw_type: true,
                },
                max_size: 1024,
            })
        );
        assert_eq!(
            abi_probe("--checks size-scan").unwrap().unwrap().checks,
            GalcoreProbeChecks {
                refusal: false,
                size_scan: true,
                hw_type: false,
            }
        );
        assert_eq!(abi_probe("--help").unwrap(), None);
        for (bad, message) in [
            ("--device", "--device needs a value"),
            ("--checks", "--checks needs a value"),
            (
                "--checks fence",
                "expected refusal, size-scan, hw-type or all",
            ),
            ("--checks refusal,", "got ''"),
            ("--max-size 60", "--max-size: expected a multiple of 8"),
            ("--max-size 100", "got '100'"),
            ("--max-size 4104", "got '4104'"),
            ("--max-size x", "got 'x'"),
            ("--commit", "unknown argument '--commit'"),
        ] {
            let e = abi_probe(bad).unwrap_err();
            assert!(e.starts_with("galcore-abi-probe: "), "{bad}: {e}");
            assert!(e.contains(message), "{bad}: {e}");
        }
        let text = galcore_abi_probe_usage();
        assert!(text.contains("no GPU command"), "{text}");
        assert!(text.contains("no DRM card or master"), "{text}");
        assert!(usage().contains("drm-harness galcore-abi-probe [--device <PATH>]"));
        assert_eq!(
            galcore_abi_probe_main(&args("--device /nonexistent/galcore")),
            ExitCode::FAILURE
        );
        assert_eq!(
            galcore_abi_probe_main(&args("--checks nope")),
            ExitCode::from(2)
        );
        assert_eq!(galcore_abi_probe_main(&args("--help")), ExitCode::SUCCESS);
    }

    #[test]
    fn hold_after_signal_option_parses() {
        match parse(&args(
            "--fence-source none --hold-after-signal-ms 3000 fence-hold",
        ))
        .unwrap()
        {
            Command::Fences(_, fo, _, scenario, _) => {
                assert_eq!(scenario, "fence-hold");
                assert_eq!(fo.hold_after_signal_ms, 3000);
                assert_eq!(fo.hold_ms, fences::HOLD_MS);
            }
            _ => panic!("not a fence run"),
        }
        assert!(parse(&args("--hold-after-signal-ms 99999999999 fence-hold")).is_err());
        assert!(parse(&args("--hold-after-signal-ms 5 all")).is_err());
    }

    #[test]
    fn frame_layers_option_parses_and_defaults_to_two() {
        let layers = |text: &str| match parse(&args(text)).unwrap() {
            Command::Fences(_, fo, _, _, _) => fo.frame_layers,
            _ => panic!("not a fence run: {text}"),
        };
        // Without the option every fence scenario keeps two layers.
        for scenario in ["fence-hold", "fence-signal", "fence-timeout", "fences"] {
            assert_eq!(
                layers(&format!("--fence-source none {scenario}")),
                fences::FrameLayers::Two
            );
        }
        assert_eq!(
            fences::FenceOptions::default().frame_layers,
            fences::FrameLayers::Two
        );
        assert_eq!(
            layers("--fence-source none --frame-layers 1 fences"),
            fences::FrameLayers::One
        );
        assert_eq!(
            layers("--fence-source none --frame-layers=1 fence-hold"),
            fences::FrameLayers::One
        );
        assert_eq!(
            layers("--fence-source galcore --frame-layers 2 fence-signal"),
            fences::FrameLayers::Two
        );
        // F3a and F3b accept it (they keep two layers when run).
        assert_eq!(
            layers("--fence-source none --frame-layers 1 fence-badfd"),
            fences::FrameLayers::One
        );
        for (text, message) in [
            (
                "--frame-layers 3 fence-hold",
                "--frame-layers: expected 1 or 2",
            ),
            (
                "--frame-layers 0 fence-hold",
                "--frame-layers: expected 1 or 2",
            ),
            (
                "--frame-layers fence-hold",
                "expected 1 or 2, not fence-hold",
            ),
            ("fence-hold --frame-layers", "--frame-layers needs a value"),
            ("--frame-layers 1 two-planes", "--frame-layers is for"),
            ("--frame-layers 1 all", "--frame-layers is for"),
            ("--frame-layers 1 implicit-hold", "--frame-layers is for"),
        ] {
            let error = parse(&args(text)).err().unwrap_or_else(|| panic!("{text}"));
            assert!(error.contains(message), "{text}: {error}");
        }
        // readiness-latch (F5) takes it, default two layers.
        let rl = |text: &str| match parse(&args(text)).unwrap() {
            Command::ReadinessLatch(_, fo, _, _, _) => fo.frame_layers,
            _ => panic!("not readiness-latch: {text}"),
        };
        assert_eq!(rl("readiness-latch"), fences::FrameLayers::Two);
        assert_eq!(
            rl("--frame-layers 1 readiness-latch"),
            fences::FrameLayers::One
        );
        assert!(usage().contains("--frame-layers <1|2>"));
    }

    #[test]
    fn all_never_runs_recovery() {
        assert!(MODE_SCENARIOS
            .iter()
            .any(|(name, _, _)| *name == "recovery"));
        assert!(!SCENARIOS
            .iter()
            .chain(LEASE_SCENARIOS.iter())
            .any(|(name, _, _)| *name == "recovery"));
    }

    #[test]
    fn a_master_loss_needs_a_master_source() {
        // Refused before anything is opened.
        let (o, _) = options("--source dlm --lease l --dlm-dir /nonexistent recovery");
        let error = scenarios::recovery(&o).err().unwrap();
        assert!(error.contains("needs --source master"), "{error}");
    }

    #[test]
    fn blocked_is_its_own_end_and_exit_status() {
        let blocked = Outcome::blocked("the connector offers only one mode".into());
        assert_eq!(
            end_of(Ok(blocked)),
            End::Blocked("the connector offers only one mode".into())
        );
        assert_eq!(exit_status(0, 0), ExitCode::SUCCESS);
        assert_eq!(exit_status(0, 1), ExitCode::from(3));
        assert_eq!(exit_status(1, 1), ExitCode::FAILURE);
    }

    #[test]
    fn help_lists_sources_producers_and_revoke() {
        let text = usage();
        for needle in [
            "--source",
            "kernel-lease",
            "dlm",
            "--producers",
            "external",
            "revoke",
            "lessor",
            "modeset",
            "recovery",
            "--loss",
            "BLOCKED",
        ] {
            assert!(text.contains(needle), "{needle}");
        }
    }
}
