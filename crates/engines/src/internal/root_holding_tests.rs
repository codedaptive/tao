// codechi:test zut
use super::root_holding::root_holding;
use crate::fake_top::FAKE_TOP;
use crate::types::Stop;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use std::path::Path;

#[test]
fn root_holding_cases() {
    let why = if cfg!(windows) {
        r"C:/work\repo\lib\root.toml: cctao cannot read it: permission denied; exceptions go in the rule file"
    } else {
        "/work/repo/lib/root.toml: cctao cannot read it: permission denied; exceptions go in the rule file"
    };
    let mut wrong = Vec::new();
    for (name, held, folder_at_name, look_fails, top, expected) in [
        ("folder itself", vec!["repo/lib/root.toml", "repo/root.toml"], false, None, None, Ok(Some("repo/lib"))),
        ("nearest ancestor", vec!["repo/root.toml", "root.toml"], false, None, None, Ok(Some("repo"))),
        ("folder at the name", vec!["repo/root.toml"], true, None, None, Ok(Some("repo"))),
        ("failed look", vec!["repo/root.toml"], false, Some(FileError::Other("permission denied".into())), None, Err(why)),
        ("not a folder goes on", vec!["repo/root.toml"], false, Some(FileError::NotAFolder), None, Ok(Some("repo"))),
        ("not a file goes on", vec!["repo/root.toml"], false, Some(FileError::NotAFile), None, Ok(Some("repo"))),
        ("at top", vec!["repo/root.toml"], false, None, Some("repo"), Ok(Some("repo"))),
        ("above top", vec!["root.toml"], false, None, Some("repo"), Ok(None)),
    ] {
        let base = Path::new(FAKE_TOP);
        let folder = base.join("repo").join("lib");
        let mut files = FakeFiles::new().with_folder(&folder);
        for file in held {
            files = files.with_file(base.join(file), "");
        }
        if folder_at_name {
            files = files.with_folder(folder.join("root.toml"));
        }
        if let Some(error) = look_fails {
            files = files.with_failing_call(FilesOp::ReadInfo, 1, error);
        }
        let top = top.map(|top| base.join(top));
        let got = root_holding(&folder, top.as_deref(), "root.toml", &files);
        let want = expected
            .map(|root| root.map(|root| base.join(root)))
            .map_err(|why: &str| Stop::Failed { code: None, stderr: why.into() });
        if got != want {
            wrong.push(format!("{name}: got {got:?}, want {want:?}"));
        }
        eprintln!("{name}: {}", if got == want { "passed" } else { "FAILED" });
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
