use super::{fake_repo_working_copy::WorkingCopy, FakeRepo};
use std::path::Path;

impl FakeRepo {
    pub(super) fn copy_mut(&mut self, top: &Path) -> &mut WorkingCopy {
        match self.copies.get_mut().get_mut(top) {
            Some(copy) => copy,
            None => panic!("register working copy first: {top:?}"),
        }
    }
}
