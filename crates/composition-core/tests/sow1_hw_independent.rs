//! SoW §1 Objective 1: a small, hardware-independent, `no_std` core.
//!
//! Host evidence only. These checks read the crate's own source at test
//! time. They do not prove hardware behaviour. Findings: none (no coupling
//! found when this file was written); a real coupling would be recorded as
//! an `#[ignore = "gap: ..."]` test.

use std::fs;
use std::path::PathBuf;

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn sources() -> Vec<(String, String)> {
    let mut v: Vec<_> = fs::read_dir(crate_dir().join("src"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .map(|p| {
            (
                p.file_name().unwrap().to_string_lossy().into_owned(),
                fs::read_to_string(&p).unwrap(),
            )
        })
        .collect();
    v.sort();
    assert!(!v.is_empty());
    v
}

/// Removes `//` comments (including doc comments), nested `/* */` comments
/// and string-literal contents, leaving code only.
fn code_only(src: &str) -> String {
    // Unit-test modules may use `std`; they are not part of the no_std build.
    let src = src.split("#[cfg(test)]").next().unwrap();
    let b: Vec<char> = src.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        let n = b.get(i + 1).copied().unwrap_or('\0');
        if c == '/' && n == '/' {
            while i < b.len() && b[i] != '\n' {
                i += 1;
            }
        } else if c == '/' && n == '*' {
            let mut depth = 0;
            while i < b.len() {
                if b[i] == '/' && b.get(i + 1) == Some(&'*') {
                    depth += 1;
                    i += 2;
                } else if b[i] == '*' && b.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    i += 1;
                }
            }
        } else if c == '"' {
            i += 1;
            while i < b.len() && b[i] != '"' {
                if b[i] == '\\' {
                    i += 1;
                }
                i += 1;
            }
            i += 1;
            out.push_str("\"\"");
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

fn words(code: &str) -> impl Iterator<Item = &str> {
    code.split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|w| !w.is_empty())
}

#[test]
fn lib_is_no_std_and_forbids_unsafe() {
    let lib = fs::read_to_string(crate_dir().join("src/lib.rs")).unwrap();
    let code = code_only(&lib);
    let no_std = code.contains("#![no_std]") || code.contains("#![cfg_attr(not(test), no_std)]");
    assert!(no_std, "lib.rs must be #![no_std]");
    assert!(
        code.contains("#![forbid(unsafe_code)]"),
        "lib.rs must forbid unsafe code"
    );
}

#[test]
fn no_source_uses_unsafe_or_std() {
    for (name, src) in sources() {
        let code = code_only(&src);
        assert!(!words(&code).any(|w| w == "unsafe"), "{name}: unsafe");
        assert!(!code.contains("extern crate"), "{name}: extern crate");
        assert!(!code.contains("std::"), "{name}: std:: path");
    }
}

#[test]
fn no_platform_or_soc_names_in_code() {
    let platform = [
        "rawfd",
        "ownedfd",
        "borrowedfd",
        "libc",
        "drm",
        "ioctl",
        "mmap",
        "mmio",
        "physaddr",
        "phys_addr",
        "physical",
    ];
    let soc = ["imx95", "imx8", "am62p", "rk3588", "bcm", "stm32"];
    for (name, src) in sources() {
        let code = code_only(&src);
        for word in words(&code) {
            let w = word.to_ascii_lowercase();
            for p in platform.iter().chain(soc.iter()) {
                assert!(
                    !w.contains(p),
                    "{name}: identifier `{word}` names platform/SoC concept `{p}`"
                );
            }
        }
    }
}

#[test]
fn cargo_toml_has_no_dependencies() {
    let toml = fs::read_to_string(crate_dir().join("Cargo.toml")).unwrap();
    let mut section = String::new();
    for line in toml.lines() {
        let line = line.split('#').next().unwrap().trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') {
            section = line.trim_matches(|c| c == '[' || c == ']').to_string();
            assert!(
                !section.contains("dependencies"),
                "unexpected table [{section}]"
            );
        } else if section.contains("dependencies") {
            panic!("dependency entry `{line}` in [{section}]");
        }
    }
}

#[test]
fn public_item_count_is_reported_and_bounded() {
    let mut total = 0;
    for (name, src) in sources() {
        let n = code_only(&src)
            .lines()
            .map(str::trim_start)
            .filter(|l| {
                ["fn", "struct", "enum", "trait", "const", "const fn"]
                    .iter()
                    .any(|k| l.starts_with(&format!("pub {k} ")))
            })
            .count();
        println!("public items in {name}: {n}");
        total += n;
    }
    println!("composition-core public items (fn/struct/enum/trait/const): {total}");
    assert!(total > 0);
    // Loose bound: growth beyond this should be noticed and justified.
    assert!(total <= 600, "public surface grew to {total} items");
}
