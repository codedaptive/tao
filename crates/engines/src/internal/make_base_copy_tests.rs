// codechi:test zut
use crate::base_copy_guard::BaseCopyGuard;
use crate::fake_copy::fake_copy;
use crate::fake_top::FAKE_TOP;
use crate::make_base_copy::make_base_copy;
use crate::types::Stop;
use crate::EnginePorts;
use ports::{Oid, RepoError};
use ports_fakes::{FakeFiles, RepoCall};
use std::path::Path;

#[test]
fn make_base_copy_arms_cleanup_before_checkout() {
    let owned = Path::new(if cfg!(windows) { r"C:\fake-temp\cctao-base-0" } else { "/fake-temp/cctao-base-0" });
    for (case, repo, succeeds) in [
        ("checkout", fake_copy(&[]), true),
        ("checkout failure", fake_copy(&[]).with_failure(RepoCall::MakeWorkingCopyAt, RepoError::Unavailable), false),
    ] {
        let files = FakeFiles::new();
        let ports = EnginePorts { repo: &repo, files: &files, ..crate::fake_ports::fake_ports() };
        let mut sink = std::io::sink();
        let mut guard = BaseCopyGuard::new(&files, &mut sink);
        let result = make_base_copy(Path::new(FAKE_TOP), &Oid("abc".into()), &mut guard, ports);
        assert_eq!(guard.copy.as_deref(), Some(owned), "{case}");
        if succeeds {
            assert_eq!(result, Ok(owned.join("base")), "{case}");
        } else {
            assert!(matches!(&result, Err(Stop::Failed { code: None, stderr })
                if stderr.starts_with(&format!("cannot make the base copy {}: ", owned.display()))),
                "{case}: {result:?}");
        }
    }
}
