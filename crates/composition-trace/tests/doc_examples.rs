//! Every example trace line in a fenced code block of `docs/trace-format.md`
//! must parse with `parse_line`.
//!
//! The doc marks no example inside a fenced block as invalid (the rejected
//! forms are inline code in the decisions section), so only valid examples
//! are tested.

use composition_trace::{parse_line, PREFIX};

fn doc() -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/trace-format.md");
    std::fs::read_to_string(path).expect("read docs/trace-format.md")
}

/// Lines starting with the parser's prefix and a space, inside ``` fences.
fn example_lines(text: &str) -> Vec<(usize, &str)> {
    let start = format!("{PREFIX} ");
    let mut in_fence = false;
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
        } else if in_fence && line.starts_with(&start) {
            out.push((i + 1, line));
        }
    }
    out
}

#[test]
fn every_fenced_example_line_parses() {
    let text = doc();
    let lines = example_lines(&text);
    assert!(
        lines.len() >= 20,
        "found only {} example lines",
        lines.len()
    );
    for (n, line) in lines {
        match parse_line(line) {
            Ok(Some(_)) => {}
            other => panic!("docs/trace-format.md:{n}: {line:?} -> {other:?}"),
        }
    }
}

#[test]
fn a_corrupted_example_is_rejected() {
    let text = doc();
    let (_, line) = example_lines(&text)
        .into_iter()
        .find(|(_, l)| l.contains(" ev=commit "))
        .expect("a commit example");
    let bad = line.replacen(" ev=commit ", " ev=bogus ", 1);
    assert!(!matches!(parse_line(&bad), Ok(Some(_))));
}
