//! Compiles `tests/c/sow_c_abi.c` against the header of `composition-ffi` and
//! the static library, runs it, and pins what it prints: for each SoW §3.2
//! (C ABI) and §3.3 item the C symbol that covers it, or "not exposed".
//!
//! The expectation is the current state of the interface, gaps included. A
//! gap that gets closed, or a symbol that goes, changes a line and fails
//! here on purpose. Host test: it claims nothing about hardware.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The JSON strings of a list that starts right after its `[`.
fn json_strings(list: &str) -> Vec<String> {
    let mut strings = Vec::new();
    let mut chars = list.chars();
    while let Some(c) = chars.next() {
        match c {
            ']' => break,
            '"' => {
                let mut string = String::new();
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => match chars.next() {
                            Some('n') => string.push('\n'),
                            Some('t') => string.push('\t'),
                            Some('r') => string.push('\r'),
                            Some('u') => {
                                let hex: String = chars.by_ref().take(4).collect();
                                let code = u32::from_str_radix(&hex, 16).unwrap();
                                string.push(char::from_u32(code).unwrap());
                            }
                            Some(other) => string.push(other),
                            None => break,
                        },
                        _ => string.push(c),
                    }
                }
                strings.push(string);
            }
            _ => {}
        }
    }
    strings
}

/// Builds the static library and returns its path, as Cargo reports it.
fn build_static_library(manifest: &Path) -> PathBuf {
    let mut build = Command::new(env!("CARGO"));
    build
        .args(["build", "--lib", "-p", "composition-ffi-staticlib"])
        .arg("--message-format=json-render-diagnostics")
        .current_dir(manifest);
    if !cfg!(debug_assertions) {
        build.arg("--release");
    }
    let output = build.output().expect("cannot run cargo");
    assert!(
        output.status.success(),
        "cargo build of the static library failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let messages = String::from_utf8_lossy(&output.stdout);
    let library = messages
        .lines()
        .filter(|line| line.contains("\"reason\":\"compiler-artifact\""))
        .filter_map(|line| line.split_once("\"filenames\":[").map(|(_, rest)| rest))
        .flat_map(json_strings)
        .map(PathBuf::from)
        .find(|path| {
            path.file_name()
                .is_some_and(|name| name == "libcomposition_engine.a")
        })
        .unwrap_or_else(|| panic!("cargo reported no libcomposition_engine.a:\n{messages}"));
    assert!(
        library.exists(),
        "static library not found at {}",
        library.display()
    );
    library
}

/// One line per item, in the order the C program prints them.
const EXPECTED: &[&str] = &[
    "SOW3 opaque-handles: covered by ce_register_buffer; uint32_t id, no fd or address in ce_buffer_info",
    "SOW3 buffer-import: not exposed; no fd or dma-buf import call, only ce_register_buffer of a caller id",
    "SOW3 buffer-registration: covered by ce_register_buffer, ce_unregister_buffer",
    "SOW3 immutable-metadata: covered by ce_buffer_info; set once at ce_register_buffer, no setter",
    "SOW3 max-buffers: covered by CE_MAX_BUFFERS, ce_register_buffer",
    "SOW3 max-layers: covered by CE_MAX_LAYERS, ce_present",
    "SOW3 max-outputs: covered by CE_MAX_OUTPUTS, ce_capabilities.outputs",
    "SOW3 max-planes: covered by CE_MAX_PLANES, ce_capabilities.planes",
    "SOW3 engine-storage: covered by CE_ENGINE_SIZE, CE_ENGINE_ALIGN, ce_engine_init",
    "SOW3 max-in-flight: covered by CE_ERR_BUSY, ce_present; one per output, no constant or query",
    "SOW3 input-readiness: covered by ce_finish_write, CE_ERR_BUFFER_NOT_READY; no fence or fd wait",
    "SOW3 timeout: covered by ce_set_latch_timeout, ce_advance_time, CE_EVENT_LATCH_TIMEOUT; latch only",
    "SOW3 cancellation: not exposed; no call withdraws a submitted frame, only replace_pending drops one",
    "SOW3 event-ordering: covered by ce_poll_event; DROPPED before RELEASED, PRESENTED before RELEASED",
    "SOW3 device-loss: covered by CE_ERR_DEVICE_LOST, CE_BACKEND_DEVICE_LOST, CE_EVENT_DEVICE_LOST",
    "SOW3 reconfiguration: covered by CE_BACKEND_CAPABILITIES_CHANGED, CE_EVENT_CAPABILITIES_CHANGED; no call to force a re-probe",
    "SOW3 plan-binding: not exposed; ce_present validates and commits in one call, no plan handle or stale-plan status",
];

#[test]
fn c_abi_covers_or_lacks_each_section3_item() {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let library = build_static_library(&manifest);

    let program = Path::new(env!("CARGO_TARGET_TMPDIR")).join("composition_ffi_sow_c_abi");
    let compiler = std::env::var("CC").unwrap_or_else(|_| "cc".into());
    let output = Command::new(&compiler)
        .args(["-std=c11", "-Wall", "-Wextra", "-Werror", "-pedantic"])
        .arg("-I")
        .arg(manifest.join("../composition-ffi/include"))
        .arg(manifest.join("tests/c/sow_c_abi.c"))
        .arg(&library)
        .args(["-lpthread", "-ldl", "-lm"])
        .arg("-o")
        .arg(&program)
        .output()
        .unwrap_or_else(|e| panic!("cannot run the C compiler `{compiler}`: {e}"));
    assert!(
        output.status.success(),
        "C compilation failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let run = Command::new(&program).output().unwrap();
    assert!(
        run.status.success(),
        "C program failed:\n{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    let stdout = String::from_utf8(run.stdout).unwrap();
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines, EXPECTED, "printed lines differ:\n{stdout}");
}
