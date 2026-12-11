//! `Rule::ruff_per_file_ignores`: the selectors a ruff rule's `params.per_file_ignores` silences, by glob.

use super::Rule;
use std::collections::BTreeMap;

impl Rule {
    /// Each glob of `params.per_file_ignores` with the string items of its list, in order: the ruff rule's own
    /// silencers for the files a glob matches, for engines to build ruff's arguments from. Empty when
    /// `per_file_ignores` is absent or not a table; a glob whose value is not a list is left out, and items that are
    /// not strings are skipped. `RuleFile::parse` has checked them on a ruff rule.
    pub fn ruff_per_file_ignores(&self) -> BTreeMap<String, Vec<String>> {
        let Some(globs) = self.params.get("per_file_ignores").and_then(|globs| globs.as_table()) else {
            return BTreeMap::new();
        };
        globs
            .iter()
            .filter_map(|(glob, items)| {
                let selectors = items.as_array()?.iter().filter_map(|item| item.as_str().map(str::to_string));
                Some((glob.clone(), selectors.collect()))
            })
            .collect()
    }
}
