// codechi:test zut
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::repo_top::repo_top;
use crate::top_or_folder::top_or_folder;
use crate::EnginePorts;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use std::path::Path;

#[test]
fn top_or_folder_states() {
    let top = Path::new(FAKE_TOP);
    let folder = top.join("db");
    let files = || FakeFiles::new().with_file(folder.join("q.sql"), "SELECT 1;");
    let unresolved = |n| files().with_failing_call(FilesOp::ResolveDir, n, FileError::NotFound);
    for (label, files, prime, expected) in [
        ("top resolves", files(), false, top),
        ("top unresolved on the second resolve, after the memo holds the top", unresolved(2), true, folder.as_path()),
        ("top unresolved on the first ask", unresolved(1), false, folder.as_path()),
    ] {
        let repo = fake_copy(&["db/q.sql"]);
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        if prime {
            assert_eq!(repo_top(&folder, ports), Ok(top.to_owned()), "{label}");
        }
        assert_eq!(top_or_folder(&folder, ports), expected, "{label}");
    }
}
