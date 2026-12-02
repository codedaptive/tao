//! `rule_loosening`: one loosening about a rule.

use super::{Loosening, LooseningKind};
use crate::Rule;

/// A loosening of `kind` about `rule`, its id as `about`, with `before` and `after` as given.
pub(super) fn rule_loosening(kind: LooseningKind, rule: &Rule, before: Option<String>, after: Option<String>) -> Loosening {
    Loosening { kind, about: rule.id.clone(), before, after }
}
