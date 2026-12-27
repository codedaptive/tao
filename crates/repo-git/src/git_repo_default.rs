use crate::{probe_memo::ProbeMemo, GitRepo};
use ccvcslib::{GitEnvPolicy, GitVcs};

impl Default for GitRepo {
    fn default() -> Self {
        Self(GitVcs { policy: GitEnvPolicy::Lifecycle }, ProbeMemo::default())
    }
}
