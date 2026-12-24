use super::{fake_repo_full_hex::full_hex, FakeRepo};
use ports::{Oid, RepoError};
use std::collections::BTreeSet;

impl FakeRepo {
    pub(super) fn history(&self, start: &Oid, seen: &mut BTreeSet<Oid>) -> Result<Vec<Oid>, RepoError> {
        let normalized = full_hex(start);
        let mut stack = vec![(normalized.as_ref().unwrap_or(start), false)];
        let mut order = Vec::new();
        while let Some((id, expanded)) = stack.pop() {
            if expanded {
                order.push(id.clone());
            } else if seen.insert(id.clone()) {
                stack.push((id, true));
                stack.extend(self.commit(id)?.details.parents.iter().rev().map(|p| (p, false)));
            }
        }
        Ok(order)
    }
}
