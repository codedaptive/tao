// codechi:test zit
#[path = "support/disk_ports.rs"]
mod disk_ports;
use std::fs;
use std::path::{Path, PathBuf};

use engines::run_rules_versioned_at;
use rules::{RelPath, RuleOutcome};

#[path = "support/git.rs"]
mod git_support;
#[path = "support/read_rule_file.rs"]
mod read_rule_file;

struct Repo(PathBuf);

impl Repo {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("engines-zit-{}-ripgrep-{name}", std::process::id()));
        fs::create_dir(&path).unwrap();
        let repo = Self(fs::canonicalize(path).unwrap());
        git_support::git(&repo.0, &["init", "-q"], b"");
        fs::create_dir_all(repo.0.join("policy/data")).unwrap();
        repo
    }

    fn write(&self, path: &str, contents: impl AsRef<[u8]>) {
        fs::write(self.0.join(path), contents).unwrap();
    }

    fn rule(&self, params: &str) {
        self.write("policy/tao.toml", format!(
            "version = 1\n[[rule]]\nid = 'text'\nengine = 'ripgrep'\ncheck = 'needle'\npaths = ['data/**']\nfix = 'Remove the match.'\n{params}"
        ));
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn findings(repo: &Path) -> Vec<(RelPath, Option<u32>, String)> {
    let file = read_rule_file::read_rule_file(&repo.join("policy/tao.toml")).unwrap();
    let runs = run_rules_versioned_at(&file, repo, &[], None, disk_ports::disk_ports()).runs;
    assert_eq!(runs.len(), 1, "{runs:?}");
    assert_eq!(runs[0].raw_chars, None);
    let RuleOutcome::Findings(hits) = &runs[0].outcome else { panic!("{:?}", runs[0]) };
    let mut actual: Vec<_> = hits.iter().map(|hit| (hit.path.clone(), hit.line(), hit.what.clone())).collect();
    actual.sort();
    actual
}

#[test]
fn ripgrep_finds_markdown_and_rust_lines_but_skips_binary() {
    assert!(procio::which("rg").is_some(), "rg is not on PATH");
    let repo = Repo::new("files");
    repo.rule("");
    repo.write("policy/data/note.md", "Heading\nneedle in Markdown\n");
    repo.write("policy/data/code.rs", "fn main() {}\n\nlet needle = 1;\n");
    repo.write("policy/data/binary.bin", b"\0needle in binary\n");
    git_support::git(&repo.0, &["add", "policy/data/note.md"], b"");
    assert_eq!(findings(&repo.0), vec![
        (RelPath::new("data/code.rs"), Some(3), "matches needle: let needle = 1;".into()),
        (RelPath::new("data/note.md"), Some(2), "matches needle: needle in Markdown".into()),
    ]);
}

macro_rules! ignore_case_rows {
    ($($name:ident => ($params:expr, $expected:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            assert!(procio::which("rg").is_some(), "rg is not on PATH");
            let repo = Repo::new(stringify!($name));
            repo.rule($params);
            repo.write("policy/data/case.md", "first\nNEEDLE in uppercase\n");
            assert_eq!(findings(&repo.0), $expected, stringify!($name));
        })+
    };
}

ignore_case_rows! {
    ripgrep_ignore_case_true_matches => (
        "params = { ignore_case = true }\n",
        vec![(RelPath::new("data/case.md"), Some(2), "matches needle: NEEDLE in uppercase".into())]
    ),
    ripgrep_without_ignore_case_does_not_match => ("", vec![]),
}

#[test]
fn ripgrep_ignores_the_environment_config() {
    assert!(procio::which("rg").is_some(), "rg is not on PATH");
    if let Some(path) = std::env::var_os("TAO_RIPGREP_CONFIG_FIXTURE") {
        assert_eq!(findings(Path::new(&path)), vec![
            (RelPath::new("data/config.md"), Some(2), "matches needle: needle in lowercase".into()),
        ]);
        return;
    }

    let repo = Repo::new("config");
    repo.rule("");
    repo.write("policy/data/config.md", "NEEDLE in uppercase\nneedle in lowercase\n");
    repo.write("ripgrep-config", "--ignore-case\n--max-count=0\n");
    for configured in [false, true] {
        let mut cmd = procio::Cmd {
            args: vec!["--exact".into(), "ripgrep_ignores_the_environment_config".into(), "--test-threads=1".into()],
            env: vec![("TAO_RIPGREP_CONFIG_FIXTURE".into(), repo.0.clone().into())],
            env_remove: vec!["RIPGREP_CONFIG_PATH".into()],
            ..procio::Cmd::new(std::env::current_exe().unwrap())
        };
        if configured {
            cmd.env.push(("RIPGREP_CONFIG_PATH".into(), repo.0.join("ripgrep-config").into()));
        }
        let out = procio::run(&cmd, &host::SystemClock::default()).unwrap();
        assert_eq!(out.code, Some(0), "configured={configured}: {}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    }
}
