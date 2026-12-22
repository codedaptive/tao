// codechi:test zut

use super::outside_repository::outside_repository;
use crate::types::Stop;
use std::path::Path;

#[test]
fn outside_repository_requires_git_and_no_dotgit_above_or_here() {
    let failed = || Stop::Failed { code: None, stderr: "not a working copy".into() };
    let missing = || Stop::NotOnPath { program: "git".into() };
    let here: &[&str] = &["work/src/pkg/.git"];
    let rows = [
        (here, failed(), Err(failed())),
        (&["work/.git"], failed(), Err(failed())),
        (&[], Stop::Failed { code: Some(128), stderr: "fatal".into() }, Ok(())),
        (&[], Stop::Failed { code: None, stderr: "git stopped".into() }, Ok(())),
        (&[], missing(), Err(missing())),
        (here, missing(), Err(missing())),
        (&["work/src/other/.git"], failed(), Ok(())),
    ];
    for (entries, stop, want) in rows {
        let entry_at = |path: &Path| entries.iter().any(|entry| Path::new(entry) == path);
        assert_eq!(outside_repository(stop, Path::new("work/src/pkg"), &entry_at), want, "{entries:?}");
    }
}
