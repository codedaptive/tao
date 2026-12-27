// codechi:test zit
use crate::entry::{Entry, Narrow, Params, Pick, RuleConfig, VersionProbe};
use crate::host::Host;
use crate::shellcheck::{parse_shellcheck, run_shellcheck_with, shell_files, shellcheck_refusal, shellcheck_version};
use crate::types::{Hit, Stop};
use crate::Skipped;
use ports::Cmd;
use rules::{Engine, RelPath, RuleFile};
use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};

#[path = "../../../tests/support/git.rs"]
mod git_support;

const LIST: &str = "# source: test\n# version: test\nSC2086\n";

struct TempRepo(PathBuf);

impl TempRepo {
    fn new(tag: &str, file: &str, contents: &str) -> Self {
        let path = std::env::temp_dir().join(format!("engines-zit-{}-shellcheck-flow-{tag}", std::process::id()));
        fs::create_dir(&path).unwrap();
        let repo = Self(fs::canonicalize(path).unwrap());
        git(&repo.0, &["init", "-q"]);
        fs::write(repo.0.join(file), contents).unwrap();
        git(&repo.0, &["add", file]);
        repo
    }
}

impl Drop for TempRepo {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn git(repo: &Path, args: &[&str]) {
    git_support::git(repo, args, b"");
}

fn check(repo: &Path) -> (Result<Vec<Hit>, Stop>, Option<usize>, Vec<Skipped>) {
    let entry = Entry {
        name: "shellcheck",
        engine: Engine::ShellCheck,
        program: "shellcheck",
        needs: &["shellcheck"],
        never: None,
        args: &[],
        pick: Pick::None,
        params: Params::Args(&[]),
        config: None,
        rule_config: RuleConfig::Taken,
        after: &[],
        narrow: Narrow::Cannot,
        version: Some(VersionProbe { args: &["--version"], read: shellcheck_version, wrap: None }),
        lines: &[],
        since: &[],
        refuse: shellcheck_refusal,
        rule_alias: crate::entry::no_alias,
        unknown: |_, _| None,
        read: parse_shellcheck,
        run: |_, _, _, _| Ok(Vec::new()),
    };
    let mut file = RuleFile::parse(
        "version = 1\n[[rule]]\nid = \"quote\"\nengine = \"shellcheck\"\ncheck = \"SC2086\"\nfix = \"Quote the variable.\"\n",
        repo,
    ).unwrap();
    let raw_chars = Cell::new(None);
    let skipped = Cell::new(Vec::new());
    let ports = crate::disk_ports::disk_ports();
    let host = Host {
        ports,
        run: &|cmd| ports.processes.run(cmd, ports.env),
        on_path: &|p| ports.processes.which(std::ffi::OsStr::new(p), ports.env).is_some(),
        raw_chars: &raw_chars,
        skipped: &skipped,
        uncertain: &Default::default(),
        base: None,
        only: &[],
        settings: &[],
    };
    let result = run_shellcheck_with(LIST, &|dir| shell_files(dir, host.ports), &entry, &file.rules.remove(0), repo, &host);
    (result, raw_chars.get(), skipped.take())
}

#[test]
fn tracked_clean_script_has_no_hits_and_counts_output() {
    let repo = TempRepo::new("clean", "clean.sh", "#!/bin/sh\nname=\"${1}\"\necho \"${name}\"\n");
    let (result, raw_chars, _) = check(&repo.0);
    assert_eq!(result, Ok(vec![]));
    assert_installed_version_is_0_11_0();
    assert_eq!(raw_chars, Some(0));
}

fn assert_installed_version_is_0_11_0() {
    let ports = crate::disk_ports::disk_ports();
    let cmd = Cmd { args: vec!["--version".into()], ..Cmd::new("shellcheck") };
    let out = ports.processes.run(&cmd, ports.env).unwrap();
    assert_eq!(shellcheck_version(&out).as_deref(), Some("0.11.0"), "the expected counts are shellcheck 0.11.0's");
}

#[test]
fn repository_without_scripts_is_no_files_and_no_check_run() {
    let repo = TempRepo::new("no-scripts", "notes.txt", "plain text\n");
    let (result, raw_chars, _) = check(&repo.0);
    assert_eq!(result, Err(Stop::NoFiles { why: "no file its engine checks".to_string() }));
    assert_eq!(raw_chars, None);
}

#[test]
fn unparsed_script_is_skipped_and_other_scripts_keep_their_hits() {
    let repo = TempRepo::new("skipped", "conflict.sh", "#!/bin/sh\n<<<<<<< HEAD\necho a\n=======\necho b\n>>>>>>> other\n");
    fs::write(repo.0.join("quote.sh"), "#!/bin/sh\necho $1\n").unwrap();
    git(&repo.0, &["add", "quote.sh"]);

    let (result, _, skipped) = check(&repo.0);
    assert!(result.is_ok(), "expected parsed file's hit, got {result:?}");
    let hits = result.unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].path, RelPath::new("quote.sh"));
    assert_eq!(hits[0].line, Some(2));
    assert_eq!(skipped.len(), 1);
    assert_eq!(skipped[0].rule, "quote");
    assert_eq!(skipped[0].engine, Engine::ShellCheck);
    assert_eq!(skipped[0].path, RelPath::new("conflict.sh"));
    assert_eq!(skipped[0].why, "SC1073 Couldn't parse this here string. Fix to allow more checks.");
}
