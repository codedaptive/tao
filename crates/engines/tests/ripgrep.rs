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
fn run_ripgrep_rows() {
    assert!(procio::which("rg").is_some(), "rg is not on PATH");
    enum Setup { Files, Outside, Unmatched, Ordered }
    let note = ("data/note.md", Some(2), "matches needle: needle in Markdown");
    let mut failures = Vec::new();
    for (name, setup, only, why, expected) in [
        ("files", Setup::Files, vec![], None, Ok(vec![
            ("data/code.rs", Some(3), "matches needle: let needle = 1;"), note,
        ])),
        ("outside-git", Setup::Outside, vec![], None, Err((None, "not a working copy"))),
        ("no-match", Setup::Unmatched, vec![], Some("its paths match no file in the rule file's folder"), Ok(vec![])),
        ("only-note", Setup::Files, vec![RelPath::new("data/note.md")], None, Ok(vec![note])),
        ("no-file-under-paths", Setup::Files, vec![RelPath::new("tao.toml")], Some(rules::NO_FILE_UNDER_PATHS_WHY), Ok(vec![])),
        ("path-and-line-order", Setup::Ordered, vec![], None, Ok(vec![
            ("data/a.md", Some(2), "matches needle: needle z"),
            ("data/a.md", Some(3), "matches needle: needle a"),
            ("data/a/b.md", Some(1), "matches needle: needle b"),
        ])),
    ] {
        let repo = Repo::new(name);
        repo.rule("");
        match setup {
            Setup::Files => {
                repo.write("policy/data/note.md", "Heading\nneedle in Markdown\n");
                repo.write("policy/data/code.rs", "fn main() {}\n\nlet needle = 1;\n");
                repo.write("policy/data/binary.bin", b"\0needle in binary\n");
                git_support::git(&repo.0, &["add", "policy/data/note.md"], b"");
            }
            Setup::Outside => {
                fs::rename(repo.0.join(".git"), repo.0.join("hidden-git")).unwrap();
                repo.write("policy/data/note.md", "needle\n");
            }
            Setup::Unmatched => repo.write("policy/other.md", "needle\n"),
            Setup::Ordered => {
                fs::create_dir(repo.0.join("policy/data/a")).unwrap();
                repo.write("policy/data/a/b.md", "needle b\n");
                repo.write("policy/data/a.md", "Heading\nneedle z\nneedle a\n");
            }
        }
        let file = read_rule_file::read_rule_file(&repo.0.join("policy/tao.toml")).unwrap();
        let runs = run_rules_versioned_at(&file, &repo.0, &only, None, disk_ports::disk_ports()).runs;
        let [run] = runs.as_slice() else {
            failures.push(format!("{name}: expected one run, got {runs:?}"));
            continue;
        };
        let actual = match &run.outcome {
            RuleOutcome::Findings(hits) => Ok(hits.iter().map(|h| (h.path.as_str(), h.line(), h.what.as_str())).collect::<Vec<_>>()),
            RuleOutcome::Failed { code, stderr, .. } => Err((*code, stderr.as_str())),
            RuleOutcome::NotAvailable { .. } => {
                failures.push(format!("{name}: {run:?}"));
                continue;
            }
        };
        if (&actual, run.no_files.as_deref(), run.raw_chars) != (&expected, why, None) {
            failures.push(format!("{name}: got {run:?}, wanted {expected:?}, no_files={why:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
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
