//! `BaseMode`: how a report with a base commit told the new findings from the old.

use serde::Serialize;

/// How the new findings were chosen against the base commit, serialized as `"compare"` or `"added_lines"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BaseMode {
    /// The base commit's findings were compared with the working tree's: a finding is new when the change caused it.
    Compare,
    /// A finding is new as `keep_added` keeps it: on a line added since the base commit, from the `git` engine at any
    /// line, with no line in a file that gained lines, or in an untracked or added file, which counts as added whole,
    /// or under an untracked nested repository.
    AddedLines,
}
