//! `Rule::ruff_ignore`: the selectors a ruff rule's `params.ignore` silences.

use super::Rule;

impl Rule {
    /// The string items of `params.ignore`, in order: the ruff rule's own silencers, for engines to build ruff's
    /// arguments from. Empty when `ignore` is absent or not a list; items that are not strings are skipped.
    /// `RuleFile::parse` has checked them on a ruff rule.
    pub fn ruff_ignore(&self) -> Vec<String> {
        self.params
            .get("ignore")
            .and_then(|ignore| ignore.as_array())
            .into_iter()
            .flatten()
            .filter_map(|item| item.as_str().map(str::to_string))
            .collect()
    }
}
