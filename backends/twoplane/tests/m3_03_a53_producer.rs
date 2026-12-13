//! HOST BUILD of the A53 producer of the link probe's ring variant
//! (`tests/board/am62p_r5f_m3_03_a53/producer/m3_a53_ring_producer.c`), run
//! against the R5F side of the ring phase (`tests/board/am62p_r5f_m3_03_link/
//! src/ring_probe.c`, the source the ring image runs, here under
//! `host/ring_host.c`) over a shared memory file under this test's own
//! temporary directory. Design: `docs/m3-03-a53-producer-design.md` §10
//! step 3.
//!
//! This is NOT a board result. Two host processes share one coherent memory,
//! the "cycle counter" is `CLOCK_MONOTONIC` in nanoseconds and the vsync is
//! every 16 ms of it: the test shows the protocol, the console line formats
//! (`scripts/am62p-a53-ring-summary-README.md`) and the pixel checksum path,
//! and claims nothing about caches, barriers or latency between the A53 and
//! the R5F (open questions 3, 4, 6). The probe touches no display register.
//! Both programs are compiled with the system C compiler (`$CC`, default
//! `cc`) and need POSIX (`mmap`, `clock_gettime`): Linux.
#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

const FLAGS: [&str; 6] = [
    "-std=c11",
    "-Wall",
    "-Wextra",
    "-Werror",
    "-pedantic",
    "-D_POSIX_C_SOURCE=200809L",
];

/// Samples per latency group, as the default `M3_RP_SAMPLES`.
const SAMPLES: usize = 16;

fn repo_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn compiler() -> String {
    std::env::var("CC").unwrap_or_else(|_| "cc".into())
}

fn work_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("m3_03_a53_producer")
}

fn run(command: &mut Command, what: &str) -> Output {
    let output = command
        .output()
        .unwrap_or_else(|e| panic!("cannot run {what}: {e}"));
    assert!(
        output.status.success(),
        "{what} failed:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

struct Programs {
    ring_host: PathBuf,
    producer: PathBuf,
}

/// Builds the host R5F side and the producer once for every test here.
fn programs() -> &'static Programs {
    static PROGRAMS: OnceLock<Programs> = OnceLock::new();
    PROGRAMS.get_or_init(|| {
        let work = work_dir();
        std::fs::create_dir_all(&work).unwrap();
        let repo = repo_dir();
        let a53 = repo.join("tests/board/am62p_r5f_m3_03_a53");
        let link = repo.join("tests/board/am62p_r5f_m3_03_link");
        let ring_host = work.join("ring_host");
        let producer = work.join("m3_a53_ring_producer");
        run(
            Command::new(compiler())
                .args(FLAGS)
                .arg("-I")
                .arg(&a53)
                .arg("-I")
                .arg(link.join("src"))
                .arg(link.join("host/ring_host.c"))
                .arg(link.join("src/ring_probe.c"))
                .arg("-o")
                .arg(&ring_host),
            "the C compiler (host R5F ring side)",
        );
        run(
            Command::new(compiler())
                .args(FLAGS)
                .arg("-I")
                .arg(&a53)
                .arg(a53.join("producer/m3_a53_ring_producer.c"))
                .arg("-o")
                .arg(&producer),
            "the C compiler (producer)",
        );
        Programs {
            ring_host,
            producer,
        }
    })
}

fn text(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

struct Session {
    r5f: Output,
    producer: Output,
}

/// Starts the host R5F side on a new file, waits until the file is there,
/// runs the producer on it and collects both, once for every test here.
fn ring() -> &'static Session {
    static SESSION: OnceLock<Session> = OnceLock::new();
    SESSION.get_or_init(|| {
        let p = programs();
        let file = work_dir().join("ring.bin");
        let _ = std::fs::remove_file(&file);
        let r5f = Command::new(&p.ring_host)
            .arg(&file)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("cannot start the host R5F side");
        let start = Instant::now();
        while !file.exists() {
            assert!(
                start.elapsed() < Duration::from_secs(20),
                "the host R5F side made no shared file"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
        let producer = Command::new(&p.producer)
            .arg("0")
            .arg("--mem")
            .arg(&file)
            .output()
            .expect("cannot run the producer");
        let r5f = r5f.wait_with_output().expect("host R5F side");
        Session { r5f, producer }
    })
}

/// Every field of a `KEY=VALUE` token list, in order.
fn fields<'a>(line: &'a str, keys: &[&str]) -> Option<Vec<&'a str>> {
    let tokens: Vec<&str> = line.split(' ').collect();
    if tokens.len() != keys.len() {
        return None;
    }
    tokens
        .iter()
        .zip(keys)
        .map(|(t, k)| t.strip_prefix(*k).and_then(|v| v.strip_prefix('=')))
        .collect()
}

fn is_hex8(v: &str) -> bool {
    v.strip_prefix("0x").is_some_and(|h| {
        h.len() == 8
            && h.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}

/// Both programs exit 0, the R5F side ends with RESULT PASS and the
/// producer's last line is its `PROD summary` with status ok.
#[test]
fn ring_phase_passes_on_the_host() {
    let s = ring();
    let r5f = text(&s.r5f);
    let prod = String::from_utf8_lossy(&s.producer.stdout).into_owned();
    assert!(
        s.producer.status.success(),
        "producer:\n{}\nR5F:\n{r5f}",
        text(&s.producer)
    );
    assert!(s.r5f.status.success(), "{r5f}");
    assert!(r5f.contains("RESULT PASS (host ring phase only"), "{r5f}");
    let last = prod.lines().last().unwrap_or("");
    let f = fields(
        last.strip_prefix("PROD summary ").unwrap_or(""),
        &["sent", "recv", "beat", "status"],
    )
    .unwrap_or_else(|| panic!("last producer line: {last}"));
    assert_eq!(f[3], "ok", "{prod}");
    assert!(r5f.contains("badcmd 0"), "{r5f}");
}

/// One SHARED line with an offset, a size and an attribute without spaces.
#[test]
fn shared_line_format() {
    let r5f = text(&ring().r5f);
    let lines: Vec<&str> = r5f.lines().filter(|l| l.starts_with("SHARED ")).collect();
    assert_eq!(lines.len(), 1, "{r5f}");
    let f = fields(&lines[0]["SHARED ".len()..], &["off", "size", "attr"]).expect("SHARED fields");
    assert!(f[0].starts_with("0x"), "{}", lines[0]);
    assert_eq!(f[1], "1032192", "8192 + 2 x 640 x 400 x 2");
    assert!(!f[2].is_empty());
}

/// SAMPLES LAT lines for each of the four direction/mode pairs, basis rt,
/// indices 1..N, cyc and us consistent with 1 cycle = 1 ns on the host.
#[test]
fn lat_lines_for_all_four_groups() {
    let r5f = text(&ring().r5f);
    for dir in ["a2r", "r2a"] {
        for mode in ["busy", "vsync"] {
            let mut index = 0;
            for line in r5f.lines().filter(|l| l.starts_with("LAT ")) {
                let f = fields(
                    &line["LAT ".len()..],
                    &["dir", "mode", "basis", "i", "cyc", "us"],
                )
                .unwrap_or_else(|| panic!("bad LAT line {line}"));
                if f[0] != dir || f[1] != mode {
                    continue;
                }
                index += 1;
                assert_eq!(f[2], "rt", "{line}");
                assert_eq!(f[3], index.to_string(), "{line}");
                let cyc: u64 = f[4].parse().expect("cyc");
                let (whole, frac) = f[5].split_once('.').expect("us with a fraction");
                assert_eq!(frac.len(), 3, "{line}");
                let ns: u64 = whole.parse::<u64>().unwrap() * 1000 + frac.parse::<u64>().unwrap();
                assert_eq!(ns, cyc, "{line}");
            }
            assert_eq!(index, SAMPLES, "{dir} {mode}:\n{r5f}");
        }
    }
}

/// The R5F's checksum of APP_1 and APP_2 equals the A53's, and the A53's
/// equals the `sum=` of its `pixsum` PROD line for the same buffer.
#[test]
fn pixels_arrive_intact() {
    let s = ring();
    let r5f = text(&s.r5f);
    let prod = String::from_utf8_lossy(&s.producer.stdout).into_owned();
    for app in ["1", "2"] {
        let line = r5f
            .lines()
            .find(|l| l.starts_with(&format!("PIXELS app={app} ")))
            .unwrap_or_else(|| panic!("no PIXELS app={app}:\n{r5f}"));
        let tokens: Vec<&str> = line.split(' ').collect();
        assert_eq!(tokens.len(), 5, "{line}");
        let a53 = tokens[2].strip_prefix("a53=").expect("a53=");
        let r = tokens[3].strip_prefix("r5f=").expect("r5f=");
        assert!(is_hex8(a53) && is_hex8(r), "{line}");
        assert_eq!(a53, r, "{line}");
        assert_eq!(tokens[4], "ok", "{line}");
        let pixsum = prod
            .lines()
            .find(|l| l.starts_with("PROD ") && l.contains(&format!(" pixsum {app} ")))
            .unwrap_or_else(|| panic!("no pixsum {app}:\n{prod}"));
        assert!(pixsum.ends_with(&format!(" sum={a53}")), "{pixsum}");
    }
}

/// Every producer line that starts with `PROD ` is a command or event line
/// of the README format or the final summary.
#[test]
fn prod_lines_format() {
    let prod = String::from_utf8_lossy(&ring().producer.stdout).into_owned();
    let mut events = 0;
    let mut commands = 0;
    for line in prod.lines().filter(|l| l.starts_with("PROD ")) {
        if line.starts_with("PROD summary ") {
            continue;
        }
        let tokens: Vec<&str> = line.split(' ').collect();
        assert!(tokens.len() == 5 || tokens.len() == 6, "{line}");
        for t in [tokens[1], tokens[3], tokens[4]] {
            assert!(t.bytes().all(|b| b.is_ascii_digit()), "{line}");
        }
        if tokens[2] == "evt" {
            events += 1;
        } else {
            commands += 1;
        }
        if tokens.len() == 6 {
            assert_eq!(tokens[2], "pixsum", "{line}");
            assert!(is_hex8(tokens[5].strip_prefix("sum=").unwrap_or("")));
        }
    }
    // HELLO, 2 x (N + 1) PING, 2 x N PONG, 2 x (ACQUIRE, DONE), BYE, plus
    // the two pixsum lines.
    assert_eq!(commands, 1 + 2 * (SAMPLES + 1) + 2 * SAMPLES + 4 + 1 + 2);
    // RESET, 2 x (N + 1) PONG, 2 x N EVT_PING, 2 x (GRANT, RELEASED).
    assert_eq!(events, 1 + 2 * (SAMPLES + 1) + 2 * SAMPLES + 4);
}

fn producer_on(file: &Path, args: &[&str]) -> Output {
    Command::new(&programs().producer)
        .args(args)
        .arg("--mem")
        .arg(file)
        .output()
        .expect("cannot run the producer")
}

/// A section with no live R5F (all zeros: no magic, no vsyncs) is refused
/// within --wait-ms, and the summary says FAIL.
#[test]
fn producer_refuses_a_dead_section() {
    programs();
    let file = work_dir().join("dead.bin");
    std::fs::write(&file, vec![0u8; 2 << 20]).unwrap();
    let out = producer_on(&file, &["0", "--wait-ms", "200"]);
    let all = text(&out);
    assert_eq!(out.status.code(), Some(1), "{all}");
    assert!(all.contains("no live R5F"), "{all}");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        stdout
            .lines()
            .last()
            .is_some_and(|l| l.starts_with("PROD summary ") && l.ends_with("status=FAIL")),
        "{stdout}"
    );
}

/// An address that is not page aligned, or none, is a usage error.
#[test]
fn producer_needs_a_page_aligned_address() {
    programs();
    let file = work_dir().join("unaligned.bin");
    std::fs::write(&file, vec![0u8; 4096]).unwrap();
    assert_eq!(producer_on(&file, &["0x10"]).status.code(), Some(2));
    assert_eq!(producer_on(&file, &[]).status.code(), Some(2));
}
