//! `shared_groups`: the rules of a rule file split into groups that can share one engine run.

use crate::shares_with::shares_with;
use rules::Rule;

/// Every index of `rules` exactly once, in groups whose members pairwise `shares_with` each other. In rule-file
/// order, a rule for which `alone` is true starts a group of its own that no later rule joins; any other rule i joins
/// the earliest group all of whose members share with it and none of which is alone, else it starts a new group.
/// Every member is checked, not only the first, because sharing is not transitive (two ruff checks may each be
/// disjoint from a third yet overlap each other). Groups are ordered by their first index; indices ascend within a
/// group.
pub(crate) fn shared_groups(rules: &[Rule], alone: &dyn Fn(&Rule) -> bool) -> Vec<Vec<usize>> {
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for (i, rule) in rules.iter().enumerate() {
        let joins = |group: &&mut Vec<usize>| group.iter().all(|&j| !alone(&rules[j]) && shares_with(&rules[j], rule));
        match if alone(rule) { None } else { groups.iter_mut().find(joins) } {
            Some(group) => group.push(i),
            None => groups.push(vec![i]),
        }
    }
    groups
}
