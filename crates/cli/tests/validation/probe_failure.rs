//! `ProbeFailure`: why `write_head_into`'s version probe read no version word, and the one place its display texts
//! live, so the head that shows them and the check that reads them back agree. Its ZUT is probe_failure_tests.rs.

use std::fmt;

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

impl ProbeFailure {
    /// Whether `text` is one `Display` can give: any variant's text, whatever error, program, args or code it holds.
    pub fn matches(text: &str) -> bool {
        text == "not installed" || text == "no version printed" || text.starts_with("no answer: ") || is_failed(text)
    }
}

/// Whether `text` is `Failed`'s: a backquoted command, then ` failed with exit ` and `None` or `Some(<i32>)`.
fn is_failed(text: &str) -> bool {
    let Some((command, code)) = text.strip_prefix('`').and_then(|rest| rest.rsplit_once("` failed with exit ")) else {
        return false;
    };
    let some_code = code.strip_prefix("Some(").and_then(|c| c.strip_suffix(')'));
    !command.is_empty() && (code == "None" || some_code.is_some_and(|c| c.parse::<i32>().is_ok()))
}
