// codechi:test zut
use super::{rebased_silencer, Silencer, SilencerSource};
use std::path::Path;

#[test]
fn rebased_silencer_moves_tao_globs_to_the_run_folder() {
    let tao = SilencerSource::Tao;
    let project = SilencerSource::Project;
    let rows: [(&str, SilencerSource, Option<&str>, Option<&str>, &str, &str, Option<&str>); 14] = [
        ("one level", tao, None, Some("tests/*"), "/repo/sub", "/repo", Some("sub/tests/*")),
        ("deeper", tao, None, Some("a/b/c.py"), "/repo/x/y", "/repo", Some("x/y/a/b/c.py")),
        ("up", tao, None, Some("tests/*"), "/repo/sub", "/repo/sub/cfg", Some("../tests/*")),
        ("sideways", tao, None, Some("tests/*"), "/repo/a", "/repo/b", Some("../a/tests/*")),
        ("same folder", tao, None, Some("tests/*"), "/repo/sub", "/repo/sub", Some("tests/*")),
        ("non-normalized cwd", tao, None, Some("tests/*"), "/repo/sub", "/repo/sub/cfg/..", Some("tests/*")),
        ("slashless", tao, None, Some("*.pyi"), "/repo/sub", "/repo", Some("*.pyi")),
        ("star", tao, None, Some("*"), "/repo/sub", "/repo", Some("*")),
        ("leading slash", tao, None, Some("/abs/*"), "/repo/sub", "/repo", Some("/abs/*")),
        ("no glob", tao, None, None, "/repo/sub", "/repo", None),
        ("project", project, None, Some("tests/*"), "/repo/sub", "/repo", Some("tests/*")),
        ("project from base", project, Some("/repo/ruff-base.toml"), Some("sub/tests/*"), "/repo/sub", "/repo/sub", Some("sub/tests/*")),
        ("project same folder", project, Some("/repo/sub/ruff.toml"), Some("tests/*"), "/repo/sub", "/repo/sub", Some("tests/*")),
        ("project slashless", project, Some("/repo/ruff-base.toml"), Some("*.py"), "/repo/sub", "/repo/sub", Some("*.py")),
    ];
    let mut failed = Vec::new();
    for (name, source, file, glob, folder, cwd, expected) in rows {
        let silencer = Silencer {
            source,
            file: file.map(Into::into),
            setting: "per_file_ignores".into(),
            glob: glob.map(String::from),
            selectors: vec!["F401".into()],
        };
        let rebased = rebased_silencer(&silencer, Path::new(folder), Path::new(cwd)).unwrap();
        let want = Silencer { glob: expected.map(String::from), ..silencer };
        if rebased != want {
            failed.push(format!("{name}: {:?}", rebased.glob));
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
