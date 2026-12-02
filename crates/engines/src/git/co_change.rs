//! `CoChange`: a git `co_change` rule's two params, read.

use rules::Scope;

/// What a git `co_change` rule asks: a change that touches a file `changed` matches must touch one `with` matches.
/// `with_globs` is the `with` list as the rule file wrote it, for the finding's text.
#[derive(Debug)]
pub(crate) struct CoChange {
    pub(crate) changed: Scope,
    pub(crate) with: Scope,
    pub(crate) with_globs: Vec<String>,
}
