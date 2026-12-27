use std::fs;
use std::path::Path;

use super::perf_fixture::PerfFixture;
use crate::clean_env::clean_env;
use crate::run_clean::run_clean;

pub fn tao_clone(parent: &Path) -> PerfFixture {
    let common = git(
        Path::new(env!("CARGO_MANIFEST_DIR")),
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    );
    let holder = parent.join("tao-v1.2.0");
    fs::create_dir(&holder).expect("cannot measure tao-v1.2.0: create clone folder");
    let dest = holder.join("repo");
    git(
        parent,
        &[
            "-c",
            "advice.detachedHead=false",
            "clone",
            "-q",
            "--branch",
            "v1.2.0",
            common.trim_end_matches('\n'),
            dest.to_str().expect("cannot measure tao-v1.2.0: non-UTF-8 destination"),
        ],
    );
    git(&dest, &["remote", "remove", "origin"]);
    assert!(dest.join("tao.toml").is_file(), "cannot measure tao-v1.2.0: missing tao.toml");
    PerfFixture {
        name: "tao-v1.2.0",
        top: dest,
        args: vec!["check".into()],
        engines: &["ast-grep", "cargo", "ruff", "swiftlint"],
    }
}

fn git(cwd: &Path, args: &[&str]) -> String {
    let out = run_clean("git", args, cwd, clean_env(None));
    assert!(
        out.code == Some(0),
        "cannot measure tao-v1.2.0: git {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).expect("cannot measure tao-v1.2.0: non-UTF-8 git output")
}
