//! `ProbeFailure`: why `write_head_into`'s version probe read no version word. Its display texts live in
//! probe_failure_display.rs, so the head that shows them and the check in probe_failure_matches.rs that reads them back
//! agree. It holds no logic of its own: its texts are proved by probe_failure_display_tests.rs and
//! probe_failure_matches_tests.rs.

/// A version probe that gave no version word. Its `Display` is the text the head line shows in the word's place.
pub enum ProbeFailure {
    /// procio found no such program: "not installed".
    NotInstalled,
    /// procio gave no answer otherwise; holds procio's error: "no answer: <error>".
    NoAnswer(String),
    /// The program answered, but `read_version` found no version in what it printed: "no version printed".
    NoVersion,
    /// The program ended with an exit code (or none) that is not its answer: "`<program> <args>` failed with exit <code:?>".
    Failed { program: String, args: String, code: Option<i32> },
}
