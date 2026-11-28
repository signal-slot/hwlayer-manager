//! A real SIGTERM sent to the built binary still ends with a `resources`
//! record and a `VERDICT` line (harness bug 4).
//!
//! The unit-level regression test for bug 4 is
//! `a_stop_never_turns_a_failure_into_a_pass` in `src/main.rs` (with
//! `hold_ends_early_when_stopped` and `the_flag_is_what_the_handler_sets` in
//! `src/stop.rs`, and the `hold_idle` tests in `src/scenarios.rs`).
//!
//! This process-level test needs a DRM device, so it is ignored. No
//! device-free path exists: every scenario opens the device and builds the
//! DRM backend (`Session::open`) before it can wait, and a non-DRM path
//! (`/dev/null`, a FIFO) fails there at once, before there is a run for the
//! signal to stop. The `dlm` source would block in a receive that does not
//! look at the stop flag, and std has no SOCK_SEQPACKET listener to fake one.
//!
//! Run it on vkms or a board, with a device whose sink is connected:
//!
//! ```text
//! DRM_HARNESS_SIGTERM_DEVICE=/dev/dri/card0 \
//!     cargo test -p composition-drm-harness --test sigterm -- --ignored
//! ```
//!
//! It runs `revoke --source kernel-lease` (this process is the lessor, so no
//! other DRM master may own the device), waits for the `hold` line, sends
//! SIGTERM with `kill`, and gives the whole run 60 s before it kills the child.

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

const TIMEOUT: Duration = Duration::from_secs(60);

#[test]
#[ignore = "needs a DRM device: run with --ignored on vkms or a board"]
fn sigterm_in_the_hold_still_writes_resources_and_verdict() {
    let device = std::env::var("DRM_HARNESS_SIGTERM_DEVICE")
        .unwrap_or_else(|_| "/dev/dri/card0".to_string());
    let mut child = Command::new(env!("CARGO_BIN_EXE_drm-harness"))
        .args(["--source", "kernel-lease", "--device", &device])
        .args(["--seconds", "3600", "revoke"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn the harness");
    let started = Instant::now();

    let stdout = child.stdout.take().expect("piped stdout");
    let (lines, received) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if lines.send(line).is_err() {
                break;
            }
        }
    });

    let mut seen: Vec<String> = Vec::new();
    let mut signalled = false;
    loop {
        let left = TIMEOUT.saturating_sub(started.elapsed());
        match received.recv_timeout(left) {
            Ok(line) => {
                let hold = line.starts_with("hold ");
                seen.push(line);
                if hold && !signalled {
                    let status = Command::new("kill")
                        .args(["-TERM", &child.id().to_string()])
                        .status()
                        .expect("run kill");
                    assert!(status.success(), "kill failed");
                    signalled = true;
                }
            }
            // The harness closed stdout (it exited).
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                let _ = child.kill();
                let _ = child.wait();
                panic!("timed out; output so far:\n{}", seen.join("\n"));
            }
        }
    }
    let status = child.wait().expect("wait for the harness");
    let log = seen.join("\n");
    assert!(signalled, "the run never reached its hold:\n{log}");
    assert!(
        seen.iter().any(|l| l.starts_with("resources ")),
        "no resources record:\n{log}"
    );
    assert!(
        seen.iter().any(|l| l.starts_with("VERDICT revoke ")),
        "no VERDICT line:\n{log}"
    );
    // The handler turned the signal into a normal end: an exit code (0 or 1),
    // not 143 and not death by signal.
    assert!(
        matches!(status.code(), Some(0) | Some(1)),
        "exit status {status:?}:\n{log}"
    );
}
