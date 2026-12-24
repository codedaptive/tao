// codechi:test zit
#[path = "support/disk_ports.rs"]
mod disk_ports;
use std::fs;
use std::path::PathBuf;

use engines::{availability_in, run_rules_versioned_at, Availability};
use rules::{Engine, RelPath, RuleOutcome};

#[path = "support/env_guard.rs"]
mod env_guard;
#[path = "support/path_without.rs"]
mod path_without;
#[path = "support/read_rule_file.rs"]
mod read_rule_file;

use env_guard::EnvGuard;

struct TempFolder(PathBuf);

impl TempFolder {
    fn new(case: &str) -> Self {
        let path = std::env::temp_dir().join(format!("engines-zit-{}-golangci-{case}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(fs::canonicalize(path).unwrap())
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

// Unix only: a symlink needs privilege on Windows.
#[cfg(unix)]
struct SymlinkGuard(PathBuf);

// Unix only: it removes the symlink the test made; a symlink needs privilege on Windows.
#[cfg(unix)]
impl Drop for SymlinkGuard {
    fn drop(&mut self) {
        fs::remove_file(&self.0).unwrap();
    }
}

#[test]
fn golangci_lint_reports_findings_and_unavailable_or_failed_runs() {
    let _environment = [
        EnvGuard::set("GOTOOLCHAIN", "auto"),
        EnvGuard::set("GOPROXY", "http://127.0.0.1:9"),
        EnvGuard::set("GOFLAGS", "-mod=mod"),
    ];
    let deprecated = "package sample\nimport \"strings\"\nfunc Title(s string) string {\n    return strings.Title(s)\n}\n";
    let clean = "package sample\n// Answer returns a constant.\nfunc Answer() int { return 42 }\n";
    let missing = "package sample\nimport \"example.invalid/none\"\nfunc Value() int { return none.X }\n";
    let twice = "package sample\nimport \"strings\"\nfunc First(s string) string {\n    return strings.Title(s)\n}\nfunc Second(s string) string {\n    return strings.Title(s)\n}\n";
    let increment = "package sample\nfunc Inc(x int) int {\n    x = x + 1\n    return x\n}\n";
    let mixed = "package sample\ntype S struct{}\nfunc (s S) A() {}\nfunc (s *S) B() {}\n";

    let mut failed = Vec::new();
    for (case, source, check, module, config) in [
        ("finding", deprecated, "staticcheck", "module example.com/finding\n\ngo 1.27\n", None),
        ("clean", clean, "staticcheck", "module example.com/clean\n\ngo 1.27\n", None),
        ("goflags", clean, "staticcheck", "module example.com/goflags\n", None),
        ("proxy", missing, "staticcheck", "module example.com/proxy\n\ngo 1.27\n\nrequire example.invalid/none v1.0.0\n", None),
        ("toolchain", deprecated, "staticcheck", "module example.com/toolchain\n\ngo 1.27\n\ntoolchain go1.27.99\n", None),
        ("unknown", clean, "nosuchlinter", "module example.com/unknown\n\ngo 1.27\n", None),
        ("absent", deprecated, "staticcheck", "module example.com/absent\n\ngo 1.27\n", None),
        ("exclusions yaml", deprecated, "staticcheck", "module example.com/exclusions-yaml\n\ngo 1.27\n", Some((".golangci.yml", "version: \"2\"\nlinters:\n  exclusions:\n    paths:\n      - a\\.go\n"))),
        ("exclusions json", deprecated, "staticcheck", "module example.com/exclusions-json\n\ngo 1.27\n", Some((".golangci.json", r#"{"version": "2", "linters": {"exclusions": {"rules": [{"path": "a\\.go", "linters": ["staticcheck"]}]}}}"#))),
        ("tests false", clean, "staticcheck", "module example.com/sample\n\ngo 1.27\n", Some((".golangci.yml", "version: \"2\"\nrun:\n  tests: false\n"))),
        ("new", deprecated, "staticcheck", "module example.com/sample\n\ngo 1.27\n", Some((".golangci.yml", "version: \"2\"\nissues:\n  new: true\n"))),
        ("new from rev", deprecated, "staticcheck", "module example.com/sample\n\ngo 1.27\n", Some((".golangci.yml", "version: \"2\"\nissues:\n  new-from-rev: HEAD\n"))),
        ("new from patch", deprecated, "staticcheck", "module example.com/sample\n\ngo 1.27\n", Some((".golangci.yml", "version: \"2\"\nissues:\n  new-from-patch: other.patch\n"))),
        ("new from merge base", deprecated, "staticcheck", "module example.com/sample\n\ngo 1.27\n", Some((".golangci.yml", "version: \"2\"\nissues:\n  new-from-merge-base: main\n"))),
        ("caps", twice, "staticcheck", "module example.com/sample\n\ngo 1.27\n", Some((".golangci.yml", "version: \"2\"\nissues:\n  max-issues-per-linter: 1\n  max-same-issues: 1\n"))),
        ("uniq by line", "package sample\nimport \"strings\"\nfunc Title(s string) string {\n    return strings.Title(strings.Title(s))\n}\n", "staticcheck", "module example.com/sample\n\ngo 1.27\n", Some((".golangci.yml", "version: \"2\"\nissues:\n  uniq-by-line: true\n"))),
        ("linter settings", deprecated, "staticcheck", "module example.com/sample\n\ngo 1.27\n", Some((".golangci.yml", "version: \"2\"\nlinters:\n  settings:\n    staticcheck:\n      checks: [\"all\", \"-SA1019\"]\n"))),
        ("empty checks", deprecated, "staticcheck", "module example.com/sample\n\ngo 1.27\n", Some((".golangci.yml", "version: \"2\"\nlinters:\n  settings:\n    staticcheck:\n      checks: []\n"))),
        ("empty string checks", deprecated, "staticcheck", "module example.com/sample\n\ngo 1.27\n", Some((".golangci.yml", "version: \"2\"\nlinters:\n  settings:\n    staticcheck:\n      checks: \"\"\n"))),
        ("revive severity", deprecated, "revive", "module example.com/sample\n\ngo 1.27\n", Some((".golangci.yml", "version: \"2\"\nlinters:\n  settings:\n    revive:\n      severity: warning\n"))),
        ("bidichk subset", deprecated, "bidichk", "module example.com/sample\n\ngo 1.27\n", Some((".golangci.yml", "version: \"2\"\nlinters:\n  settings:\n    bidichk:\n      right-to-left-override: true\n"))),
        ("default checks", deprecated, "staticcheck", "module example.com/sample\n\ngo 1.27\n", Some((".golangci.yml", "version: \"2\"\nlinters:\n  settings:\n    staticcheck:\n      checks: [\"all\", \"-ST1000\", \"-ST1003\", \"-ST1016\", \"-ST1020\", \"-ST1021\", \"-ST1022\"]\n"))),
        ("gocritic enabled checks", increment, "gocritic", "module example.com/sample\n\ngo 1.27\n", Some((".golangci.yml", "version: \"2\"\nlinters:\n  settings:\n    gocritic:\n      enabled-checks: [hugeParam]\n"))),
        ("gocritic enabled tags", increment, "gocritic", "module example.com/sample\n\ngo 1.27\n", Some((".golangci.yml", "version: \"2\"\nlinters:\n  settings:\n    gocritic:\n      enabled-tags: [performance]\n"))),
        ("recvcheck built-in exclusions", mixed, "recvcheck", "module example.com/sample\n\ngo 1.27\n", Some((".golangci.yml", "version: \"2\"\nlinters:\n  settings:\n    recvcheck:\n      disable-builtin: false\n"))),
        ("nlreturn block size one", increment, "nlreturn", "module example.com/sample\n\ngo 1.27\n", Some((".golangci.yml", "version: \"2\"\nlinters:\n  settings:\n    nlreturn:\n      block-size: 1\n"))),
        ("testpackage default skip", clean, "testpackage", "module example.com/sample\n\ngo 1.27\n", Some((".golangci.yml", "version: \"2\"\nlinters:\n  settings:\n    testpackage:\n      skip-regexp: '(export|internal)_test\\.go'\n"))),
    ] {
        let result = std::panic::catch_unwind(|| {
            let folder = TempFolder::new(case);
            assert_eq!(availability_in(Engine::GolangciLint, &folder.0, disk_ports::disk_ports()), Availability::Available);
            fs::write(folder.0.join("go.mod"), module).unwrap();
            if case == "proxy" {
                fs::write(folder.0.join("go.sum"), "example.invalid/none v1.0.0 h1:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=\nexample.invalid/none v1.0.0/go.mod h1:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=\n").unwrap();
            }
            fs::write(folder.0.join("a.go"), source).unwrap();
            if case == "tests false" {
                fs::write(folder.0.join("a_test.go"), deprecated).unwrap();
            }
            if case == "testpackage default skip" {
                fs::write(folder.0.join("a_test.go"), "package sample\nimport \"testing\"\nfunc TestAnswer(t *testing.T) {}\n").unwrap();
            }
            if matches!(case, "new" | "new from rev" | "new from patch" | "new from merge base") {
                fs::write(folder.0.join("other.txt"), "before\n").unwrap();
                for args in [
                    &["init", "-b", "main"][..],
                    &["add", "a.go", "go.mod", "other.txt"][..],
                    &["commit", "-m", "initial"][..],
                ] {
                    let null = if cfg!(windows) { "NUL" } else { "/dev/null" };
                    let status = std::process::Command::new("git")
                        .current_dir(&folder.0)
                        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "commit.gpgsign=false", "-c", "core.hooksPath="])
                        .args(args)
                        .env("GIT_CONFIG_GLOBAL", null)
                        .env("GIT_CONFIG_SYSTEM", null)
                        .status().unwrap();
                    assert!(status.success(), "{case}: git {args:?}: {status}");
                }
                if case == "new from patch" {
                    fs::write(folder.0.join("other.patch"), "--- a/other.txt\n+++ b/other.txt\n@@ -1 +1,2 @@\n before\n+after\n").unwrap();
                }
            }
            if let Some((name, text)) = config {
                fs::write(folder.0.join(name), text).unwrap();
            }
            fs::write(folder.0.join("tao.toml"), format!(r#"version = 1
[[rule]]
id = "go-static"
engine = "golangci-lint"
check = "{check}"
kind = "quality"
severity = "warning"
fix = "Use a replacement for the deprecated function."
"#)).unwrap();
            let file = read_rule_file::read_rule_file(&folder.0.join("tao.toml")).unwrap();
            #[cfg(unix)]
            let link = (case == "finding").then(|| {
                let path = std::env::temp_dir().join(format!("engines-zit-{}-golangci-finding-link", std::process::id()));
                std::os::unix::fs::symlink(&folder.0, &path).unwrap();
                SymlinkGuard(path)
            });
            #[cfg(unix)]
            let _pwd = link.as_ref().map(|link| EnvGuard::set("PWD", &link.0));
            let _path = (case == "absent")
                .then(|| EnvGuard::set("PATH", path_without::path_without(&std::env::var_os("PATH").unwrap(), "golangci-lint")));
            let runs = run_rules_versioned_at(&file, &folder.0, &[], None, disk_ports::disk_ports()).runs;
            assert_eq!(runs.len(), 1, "{case}: {runs:?}");
            match case {
                "finding" => {
                    let RuleOutcome::Findings(findings) = &runs[0].outcome else {
                        panic!("{case}: expected Findings, got {:?}", runs[0].outcome);
                    };
                    assert_eq!(findings.len(), 1, "{case}: {findings:?}");
                    assert_eq!(findings[0].rule, "go-static");
                    assert_eq!(findings[0].path, RelPath::new("a.go"));
                    assert_eq!(findings[0].line(), Some(4));
                    assert_eq!(findings[0].col, Some(12));
                    assert!(findings[0].what.starts_with("SA1019:"), "{:?}", findings[0]);
                    assert_eq!(findings[0].fix, "Use a replacement for the deprecated function.");
                    assert!(runs[0].raw_chars.is_some());
                }
                "clean" => assert_eq!(runs[0].outcome, RuleOutcome::Findings(vec![]), "{case}"),
                "goflags" => {
                    assert_eq!(runs[0].outcome, RuleOutcome::Findings(vec![]), "{case}");
                    assert_eq!(fs::read(folder.0.join("go.mod")).unwrap(), b"module example.com/goflags\n");
                }
                "proxy" => {
                    let RuleOutcome::Failed { stderr, .. } = &runs[0].outcome else {
                        panic!("{case}: expected Failed, got {:?}", runs[0].outcome);
                    };
                    assert!(stderr.contains("module lookup disabled by GOPROXY=off"), "{stderr}");
                }
                "toolchain" => {
                    let RuleOutcome::Findings(findings) = &runs[0].outcome else {
                        panic!("{case}: expected Findings, got {:?}", runs[0].outcome);
                    };
                    assert_eq!(findings.len(), 1, "{case}: {findings:?}");
                    assert!(findings[0].what.starts_with("SA1019:"), "{:?}", findings[0]);
                }
                "unknown" => {
                    let RuleOutcome::NotAvailable { why, .. } = &runs[0].outcome else {
                        panic!("{case}: expected NotAvailable, got {:?}", runs[0].outcome);
                    };
                    assert!(why.contains("nosuchlinter"), "{why}");
                }
                "absent" => {
                    assert_eq!(runs[0].outcome, RuleOutcome::NotAvailable {
                        rule: "go-static".into(),
                        engine: Engine::GolangciLint,
                        why: "golangci-lint not found on PATH".into(),
                    });
                    assert_eq!(runs[0].raw_chars, None);
                }
                "exclusions yaml" | "exclusions json" => {
                    let RuleOutcome::Failed { stderr, .. } = &runs[0].outcome else {
                        panic!("{case}: expected Failed, got {:?}", runs[0].outcome);
                    };
                    let name = config.unwrap().0;
                    assert_eq!(stderr, &format!("golangci-lint config `{name}` sets `linters.exclusions`, which leaves out findings or files; the rule file is the only home for an exception, so cctao reads no findings under it"), "{case}");
                }
                "linter settings" | "empty checks" | "empty string checks" => {
                    let RuleOutcome::Failed { stderr, .. } = &runs[0].outcome else {
                        panic!("{case}: expected Failed, got {:?}", runs[0].outcome);
                    };
                    assert_eq!(stderr, "golangci-lint config `.golangci.yml` sets `linters.settings.staticcheck.checks`, which leaves out findings or files; the rule file is the only home for an exception, so cctao reads no findings under it", "{case}");
                }
                "revive severity" => {
                    let RuleOutcome::Failed { stderr, .. } = &runs[0].outcome else {
                        panic!("{case}: expected Failed, got {:?}", runs[0].outcome);
                    };
                    assert_eq!(stderr, "golangci-lint config `.golangci.yml` sets `linters.settings.revive.severity` without `enable-default-rules: true` or `enable-all-rules: true`, so revive runs none of its rules; the rule file is the only home for an exception, so cctao reads no findings under it", "{case}");
                }
                "bidichk subset" => {
                    let RuleOutcome::Failed { stderr, .. } = &runs[0].outcome else {
                        panic!("{case}: expected Failed, got {:?}", runs[0].outcome);
                    };
                    assert_eq!(stderr, "golangci-lint config `.golangci.yml` sets `linters.settings.bidichk.right-to-left-override` without all nine of bidichk's characters set true, so bidichk checks only the characters set true; the rule file is the only home for an exception, so cctao reads no findings under it", "{case}");
                }
                "default checks" | "gocritic enabled checks" | "gocritic enabled tags" => {
                    let RuleOutcome::Findings(findings) = &runs[0].outcome else {
                        panic!("{case}: expected Findings, got {:?}", runs[0].outcome);
                    };
                    assert_eq!(findings.len(), 1, "{case}: {findings:?}");
                    assert_eq!(findings[0].path, RelPath::new("a.go"), "{case}: {findings:?}");
                    let (line, prefix) = if case == "default checks" { (4, "SA1019:") } else { (3, "assignOp:") };
                    assert_eq!(findings[0].line(), Some(line), "{case}: {findings:?}");
                    assert!(findings[0].what.starts_with(prefix), "{case}: {findings:?}");
                }
                "recvcheck built-in exclusions" | "nlreturn block size one" | "testpackage default skip" => {
                    let RuleOutcome::Findings(findings) = &runs[0].outcome else {
                        panic!("{case}: expected Findings, got {:?}", runs[0].outcome);
                    };
                    assert_eq!(findings.len(), 1, "{case}: {findings:?}");
                    let (path, line, prefix) = match case {
                        "recvcheck built-in exclusions" => ("a.go", 2, "the methods of \"S\" use pointer receiver and non-pointer receiver"),
                        "nlreturn block size one" => ("a.go", 4, "return with no blank line before"),
                        "testpackage default skip" => ("a_test.go", 1, "package should be `sample_test` instead of `sample`"),
                        _ => unreachable!(),
                    };
                    assert_eq!(findings[0].path, RelPath::new(path), "{case}: {findings:?}");
                    assert_eq!(findings[0].line(), Some(line), "{case}: {findings:?}");
                    assert!(findings[0].what.starts_with(prefix), "{case}: {findings:?}");
                }
                "tests false" | "new" | "new from rev" | "new from patch" | "new from merge base" | "caps" | "uniq by line" => {
                    let RuleOutcome::Findings(findings) = &runs[0].outcome else {
                        panic!("{case}: expected Findings, got {:?}", runs[0].outcome);
                    };
                    let lines: &[u32] = match case {
                        "caps" => &[4, 7],
                        "uniq by line" => &[4, 4],
                        _ => &[4],
                    };
                    assert_eq!(findings.len(), lines.len(), "{case}: {findings:?}");
                    let path = if case == "tests false" { "a_test.go" } else { "a.go" };
                    for finding in findings {
                        assert_eq!(finding.path, RelPath::new(path), "{case}: {finding:?}");
                        assert!(finding.what.starts_with("SA1019:"), "{case}: {finding:?}");
                    }
                    let mut actual: Vec<_> = findings.iter().map(|finding| finding.line()).collect();
                    actual.sort();
                    assert_eq!(actual, lines.iter().copied().map(Some).collect::<Vec<_>>(), "{case}");
                }
                _ => unreachable!(),
            }
        });
        if result.is_err() {
            failed.push(case);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
