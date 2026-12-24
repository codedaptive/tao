// codechi:test zut
use crate::GitRepo;

#[test]
fn git_repo_default_uses_the_lifecycle_policy() {
    assert!(matches!(GitRepo::default().0.policy, ccvcslib::GitEnvPolicy::Lifecycle));
}
