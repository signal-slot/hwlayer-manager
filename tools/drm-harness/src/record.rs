//! Structured one-line records: `kind key=value key=value ...`.
//!
//! Values that are empty or contain white space, `"`, `\` or `=` are written
//! in double quotes with `"` and `\` escaped, so that a line splits into
//! fields with a simple shell-like tokenizer.

use std::borrow::Cow;
use std::fmt::{self, Display};

/// One output line.
#[derive(Clone, Debug)]
pub struct Record {
    line: String,
}

impl Record {
    /// Starts a record of the given kind (the first token of the line).
    pub fn new(kind: &str) -> Self {
        Self {
            line: kind.to_string(),
        }
    }

    /// Appends `key=value`.
    pub fn field(mut self, key: &str, value: impl Display) -> Self {
        self.line.push(' ');
        self.line.push_str(key);
        self.line.push('=');
        self.line.push_str(&quote(&value.to_string()));
        self
    }

    /// Appends `key=value` if there is a value.
    pub fn field_opt(self, key: &str, value: Option<impl Display>) -> Self {
        match value {
            Some(value) => self.field(key, value),
            None => self,
        }
    }

    /// Prints the record on standard output.
    pub fn emit(self) {
        println!("{}", self.line);
    }
}

impl Display for Record {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.line)
    }
}

/// Quotes a value if it would not survive splitting at white space and `=`.
pub fn quote(value: &str) -> Cow<'_, str> {
    let plain = !value.is_empty()
        && !value
            .chars()
            .any(|c| c.is_whitespace() || c == '"' || c == '\\' || c == '=');
    if plain {
        return Cow::Borrowed(value);
    }
    let mut quoted = String::with_capacity(value.len() + 2);
    quoted.push('"');
    for c in value.chars() {
        match c {
            '"' | '\\' => {
                quoted.push('\\');
                quoted.push(c);
            }
            '\n' => quoted.push_str("\\n"),
            '\t' => quoted.push_str("\\t"),
            c => quoted.push(c),
        }
    }
    quoted.push('"');
    Cow::Owned(quoted)
}

/// The final line of a scenario: `VERDICT <scenario> PASS|FAIL <reason>`.
///
/// The reason is free text to the end of the line, on one line.
pub fn verdict_line(scenario: &str, pass: bool, reason: &str) -> String {
    verdict_text(scenario, if pass { "PASS" } else { "FAIL" }, reason)
}

/// The final line of a scenario that could not run here:
/// `VERDICT <scenario> BLOCKED <reason>`.
pub fn blocked_line(scenario: &str, reason: &str) -> String {
    verdict_text(scenario, "BLOCKED", reason)
}

fn verdict_text(scenario: &str, word: &str, reason: &str) -> String {
    let reason: String = reason
        .chars()
        .map(|c| if c == '\n' || c == '\r' { ' ' } else { c })
        .collect();
    format!("VERDICT {scenario} {word} {}", reason.trim())
}

/// Joins values with commas, for list-valued fields such as plane ids.
pub fn list<T: Display>(items: impl IntoIterator<Item = T>) -> String {
    let mut out = String::new();
    for (index, item) in items.into_iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str(&item.to_string());
    }
    if out.is_empty() {
        out.push('-');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_fields() {
        let r = Record::new("frame").field("n", 3).field("plane", 31);
        assert_eq!(r.to_string(), "frame n=3 plane=31");
    }

    #[test]
    fn quoted_fields() {
        assert_eq!(quote("LVDS-1"), "LVDS-1");
        assert_eq!(quote(""), "\"\"");
        assert_eq!(quote("a b"), "\"a b\"");
        assert_eq!(quote("x=y"), "\"x=y\"");
        assert_eq!(quote("say \"hi\""), "\"say \\\"hi\\\"\"");
        assert_eq!(quote("a\\b"), "\"a\\\\b\"");
        assert_eq!(quote("two\nlines"), "\"two\\nlines\"");
        let r = Record::new("error").field("message", "Permission denied (os error 13)");
        assert_eq!(
            r.to_string(),
            "error message=\"Permission denied (os error 13)\""
        );
    }

    #[test]
    fn optional_fields() {
        let r = Record::new("x")
            .field_opt("a", Some(1))
            .field_opt("b", None::<u32>);
        assert_eq!(r.to_string(), "x a=1");
    }

    #[test]
    fn verdicts() {
        assert_eq!(
            verdict_line("two-planes", true, "2 planes: 31,32"),
            "VERDICT two-planes PASS 2 planes: 31,32"
        );
        assert_eq!(
            verdict_line("rotate", false, "line one\nline two "),
            "VERDICT rotate FAIL line one line two"
        );
        assert_eq!(
            blocked_line("modeset", "one mode\n"),
            "VERDICT modeset BLOCKED one mode"
        );
    }

    // Golden text of the lines that scripts/board-scenarios.sh parses. The
    // script reads them with `grep "^VERDICT <name> "` and a
    // `case "VERDICT <name> PASS"*` (check_verdict, board-scenarios.sh), and
    // `grep '^VERDICT modeset '` plus `"VERDICT modeset BLOCKED"*` and
    // `${v#VERDICT modeset BLOCKED }` (row_a5). Do not change the text without
    // changing the scripts.

    #[test]
    fn golden_pass_line() {
        // check_verdict: `grep "^VERDICT $2 "`, then `"VERDICT $2 PASS"*`.
        let line = verdict_line("revoke", true, "device lost reported");
        assert_eq!(line, "VERDICT revoke PASS device lost reported");
        assert!(line.starts_with("VERDICT revoke "));
        assert!(line.starts_with("VERDICT revoke PASS"));
    }

    #[test]
    fn golden_fail_line() {
        // check_verdict: any other word after the name is a row failure.
        let line = verdict_line("recovery", false, "no relatch");
        assert_eq!(line, "VERDICT recovery FAIL no relatch");
        assert!(!line.starts_with("VERDICT recovery PASS"));
    }

    #[test]
    fn golden_blocked_line() {
        // row_a5: `"VERDICT modeset BLOCKED"*` and the reason is what is left
        // after the prefix `VERDICT modeset BLOCKED ` (with its space).
        let line = blocked_line("modeset", "connector offers one mode");
        assert_eq!(line, "VERDICT modeset BLOCKED connector offers one mode");
        assert_eq!(
            line.strip_prefix("VERDICT modeset BLOCKED "),
            Some("connector offers one mode")
        );
    }

    #[test]
    fn golden_verdict_is_one_line() {
        // The scripts take the last `^VERDICT ` line with grep | tail -n 1:
        // a reason with line breaks must not split it.
        let line = verdict_line("rotate", true, "a\r\nb\n");
        assert_eq!(line, "VERDICT rotate PASS a  b");
        assert!(!line.contains('\n') && !line.contains('\r'));
        // The sigterm cut-off line (main.rs CUT_OFF_REASON) is a FAIL.
        assert_eq!(
            verdict_line(
                "rotate",
                false,
                "stopped by SIGTERM or SIGINT before the checks were made"
            ),
            "VERDICT rotate FAIL stopped by SIGTERM or SIGINT before the checks were made"
        );
    }

    #[test]
    fn golden_resources_line() {
        // row_a6: `grep -q '^resources scenario=recovery '`, so `scenario` is
        // the first field and followed by a space. The measured fields
        // (stats.rs Usage::fields_since) follow, starting with wall_ms.
        let usage = crate::stats::Usage::now();
        let line = usage
            .fields_since(Record::new("resources").field("scenario", "recovery"))
            .to_string();
        assert!(
            line.starts_with("resources scenario=recovery wall_ms="),
            "{line}"
        );
        let bare = Record::new("resources").field("scenario", "recovery");
        assert_eq!(bare.to_string(), "resources scenario=recovery");
    }

    #[test]
    fn golden_error_line() {
        // Not read by board-scenarios.sh. harness-summary.py reads `error`
        // records as events; a message with spaces is quoted.
        let r = Record::new("error")
            .field("scenario", "modeset")
            .field("message", "no DRM device");
        assert_eq!(
            r.to_string(),
            "error scenario=modeset message=\"no DRM device\""
        );
    }

    #[test]
    fn golden_commit_line() {
        // board-scenarios.sh check_commits / latched_step: kind `commit`,
        // `step=<name>` as one whitespace-free token, and
        // `latency_us=[0-9]+` as an unquoted number (awk `$i ~
        // /^latency_us=[0-9]+$/`). `fld` splits on white space, so a value
        // with a space would be cut at the space (and its quotes dropped).
        let r = Record::new("commit")
            .field("step", "recovery-before")
            .field("submission", 7)
            .field("validate_us", 120)
            .field("commit_us", 340)
            .field("latency_us", 16700);
        assert_eq!(
            r.to_string(),
            "commit step=recovery-before submission=7 validate_us=120 commit_us=340 latency_us=16700"
        );
    }

    #[test]
    fn lists() {
        assert_eq!(list([31, 32]), "31,32");
        assert_eq!(list(Vec::<u32>::new()), "-");
    }
}
