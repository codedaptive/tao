// codechi:test zit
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

    for (case, source, check, module) in [
        ("finding", deprecated, "staticcheck", "module example.com/finding\n\ngo 1.27\n"),
        ("clean", clean, "staticcheck", "module example.com/clean\n\ngo 1.27\n"),
        ("goflags", clean, "staticcheck", "module example.com/goflags\n"),
        ("proxy", missing, "staticcheck", "module example.com/proxy\n\ngo 1.27\n\nrequire example.invalid/none v1.0.0\n"),
        ("toolchain", deprecated, "staticcheck", "module example.com/toolchain\n\ngo 1.27\n\ntoolchain go1.27.99\n"),
        ("unknown", clean, "nosuchlinter", "module example.com/unknown\n\ngo 1.27\n"),
        ("absent", deprecated, "staticcheck", "module example.com/absent\n\ngo 1.27\n"),
    ] {
        let folder = TempFolder::new(case);
        assert_eq!(availability_in(Engine::GolangciLint, &folder.0), Availability::Available);
        fs::write(folder.0.join("go.mod"), module).unwrap();
        if case == "proxy" {
            fs::write(folder.0.join("go.sum"), "example.invalid/none v1.0.0 h1:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=\nexample.invalid/none v1.0.0/go.mod h1:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=\n").unwrap();
        }
        fs::write(folder.0.join("a.go"), source).unwrap();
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
        // Unix only: Windows has no shell PWD to name the link, and a symlink there needs privilege.
        #[cfg(unix)]
        let link = (case == "finding").then(|| {
            let path = std::env::temp_dir().join(format!("engines-zit-{}-golangci-finding-link", std::process::id()));
            std::os::unix::fs::symlink(&folder.0, &path).unwrap();
            SymlinkGuard(path)
        });
        // Unix only: it sets PWD to the link made above; Windows has no shell PWD, and a symlink there needs privilege.
        #[cfg(unix)]
        let _pwd = link.as_ref().map(|link| EnvGuard::set("PWD", &link.0));
        let _path = (case == "absent")
            .then(|| EnvGuard::set("PATH", path_without::path_without(&std::env::var_os("PATH").unwrap(), "golangci-lint")));
        let runs = run_rules_versioned_at(&file, &folder.0, &[], None).runs;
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
            _ => unreachable!(),
        }
    }
}
