//! One table header line of a TOML text, with where it and its attached comments begin.

/// A line whose first non-blank character is `[` and which parses on its own as a TOML document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct HeaderLine {
    /// The byte where the header line begins.
    pub(super) start: usize,
    /// The byte where the lines that go with this header begin: the first of the comment lines directly above it
    /// (no blank line between them and it), or `start` when there are none. The table before it ends here.
    pub(super) lead: usize,
    /// The line without its surrounding blanks and line ending.
    pub(super) trimmed: String,
    /// The table's key path, read from the line's own parse: `[ tool . "ruff" ]` is `["tool", "ruff"]`.
    pub(super) path: Vec<String>,
}
