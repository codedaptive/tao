//! `Display` for `ProbeFailure`: the text a head line shows in place of the version word. Its unit tests are in
//! probe_failure_display_tests.rs.

use std::fmt;

use crate::probe_failure::ProbeFailure;

impl fmt::Display for ProbeFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProbeFailure::NotInstalled => f.write_str("not installed"),
            ProbeFailure::NoAnswer(error) => write!(f, "no answer: {error}"),
            ProbeFailure::NoVersion => f.write_str("no version printed"),
            ProbeFailure::Failed { program, args, code } => write!(f, "`{program} {args}` failed with exit {code:?}"),
        }
    }
}
