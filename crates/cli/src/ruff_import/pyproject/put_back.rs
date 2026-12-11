//! What putting the ruff tables back into pyproject.toml gives.

/// pyproject.toml with the pieces back in, and one line per piece saying where it went when the text had changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PutBack {
    /// The text with every piece in.
    pub(crate) text: String,
    /// Empty for an exact put-back; else one line per piece, in the pieces' order.
    pub(crate) said: Vec<String>,
}
