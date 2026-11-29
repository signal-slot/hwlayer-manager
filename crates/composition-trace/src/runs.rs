//! Splitting a board log into runs.
//!
//! A board log holds several runs back to back, mixed with other output.
//! [`runs`] cuts it at every `hdr` record (`docs/trace-format.md`: the header
//! is written once per run and `seq` restarts at 0 with it) and parses every
//! trace line with [`parse_line`]. Lines that do not start with the prefix
//! are skipped by that function's rule; a line ending in `\r\n` is accepted.
//!
//! This module needs the `alloc` crate for the record lists; the rest of the
//! crate does not.

extern crate alloc;

use alloc::vec::Vec;

use crate::{parse_line, ParseError, Record};

/// One run: the trace records from a `hdr` line up to the next one.
///
/// A log that has trace lines before any `hdr` line gets a first run that
/// starts with its first trace line instead.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run<'a> {
    /// 1-based line number of the run's first record.
    pub first_line: usize,
    /// Each record with its 1-based line number, in log order.
    pub records: Vec<(usize, Record<'a>)>,
}

/// A trace line [`parse_line`] refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunError {
    /// 1-based line number in the log.
    pub line: usize,
    /// Why the line was refused.
    pub error: ParseError,
}

impl core::fmt::Display for RunError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "line {}: {}", self.line, self.error)
    }
}

/// The iterator returned by [`runs`].
#[derive(Clone, Debug)]
pub struct Runs<'a> {
    lines: core::str::SplitInclusive<'a, char>,
    line_no: usize,
    pending: Option<Run<'a>>,
    done: bool,
}

/// Splits `text` into runs.
///
/// Yields each [`Run`] when the next `hdr` record or the end of the text
/// ends it. A log without trace lines yields nothing. The first line
/// [`parse_line`] refuses yields one `Err` carrying its line number and ends
/// the iteration; the run being built is dropped.
pub fn runs(text: &str) -> Runs<'_> {
    Runs {
        lines: text.split_inclusive('\n'),
        line_no: 0,
        pending: None,
        done: false,
    }
}

impl<'a> Iterator for Runs<'a> {
    type Item = Result<Run<'a>, RunError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        for line in self.lines.by_ref() {
            self.line_no += 1;
            let line_no = self.line_no;
            match parse_line(line) {
                Ok(None) => {}
                Err(error) => {
                    self.done = true;
                    self.pending = None;
                    return Some(Err(RunError {
                        line: line_no,
                        error,
                    }));
                }
                Ok(Some(rec)) => {
                    let starts = matches!(rec, Record::Header { .. });
                    let mut finished = None;
                    if starts || self.pending.is_none() {
                        finished = self.pending.replace(Run {
                            first_line: line_no,
                            records: Vec::new(),
                        });
                    }
                    if let Some(run) = self.pending.as_mut() {
                        run.records.push((line_no, rec));
                    }
                    if let Some(run) = finished {
                        return Some(Ok(run));
                    }
                }
            }
        }
        self.done = true;
        self.pending.take().map(Ok)
    }
}
