//! Checks the JSON Lines of `examples/advise_json.rs`: one object per line,
//! balanced brackets and quotes, and the same output twice. Host-only; no
//! subprocess, no hardware.

#![forbid(unsafe_code)]

#[path = "../examples/advise_json.rs"]
#[allow(dead_code)]
mod advise_json;

/// Brackets and quotes balance, ignoring what is inside strings.
fn balanced(line: &str) -> bool {
    let mut stack = Vec::new();
    let mut in_str = false;
    let mut escaped = false;
    for c in line.chars() {
        if in_str {
            match (escaped, c) {
                (true, _) => escaped = false,
                (false, '\\') => escaped = true,
                (false, '"') => in_str = false,
                _ => {}
            }
            continue;
        }
        match c {
            '"' => in_str = true,
            '{' | '[' => stack.push(c),
            '}' | ']' => {
                let open = if c == '}' { '{' } else { '[' };
                if stack.pop() != Some(open) {
                    return false;
                }
            }
            _ => {}
        }
    }
    stack.is_empty() && !in_str
}

#[test]
fn every_line_is_a_balanced_object() {
    let out = advise_json::render_all();
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), advise_json::scenes().len());
    assert!((3..=5).contains(&lines.len()));
    assert!(out.ends_with('\n'));
    for line in lines {
        assert!(line.starts_with('{'), "{line}");
        assert!(line.ends_with('}'), "{line}");
        assert!(balanced(line), "{line}");
        assert!(line.contains("\"advice\":") && line.contains("\"error\":"));
    }
}

#[test]
fn same_input_gives_same_output() {
    assert_eq!(advise_json::render_all(), advise_json::render_all());
}

#[test]
fn scene_names_are_distinct_and_present() {
    let out = advise_json::render_all();
    let scenes = advise_json::scenes();
    for (i, a) in scenes.iter().enumerate() {
        assert!(out.contains(&format!("\"scene\":\"{}\"", a.name)));
        for b in &scenes[i + 1..] {
            assert_ne!(a.name, b.name);
        }
    }
}
