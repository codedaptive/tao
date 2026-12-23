// codechi:test zit
use crate::real_ports::real_ports;
use crate::real_report_ports::real_report_ports;
use cli::CheckWorld;
use report::ApprovalCheck;
use rules::{Exception, RuleFile};
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

const RULE_FILE: &str = r#"version = 1

[[rule]]
id = "lint-all"
engine = "clippy"
check = "clippy::all"
fix = "Do what clippy says."
"#;

/// The next number for a folder name, unique within this process.
static NEXT: AtomicU64 = AtomicU64::new(0);

/// A folder under the system temp folder that this test made, removed on drop (also when an assertion fails).
struct TempFolder(PathBuf);

impl TempFolder {
    /// A new folder named by the process id and the next free number; a name already taken moves on to the next.
    fn new(tag: &str) -> TempFolder {
        loop {
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!("cctao-cli-cw-{}-{n}-{tag}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return TempFolder(path),
                Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("cannot make {}: {e}", path.display()),
            }
        }
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A rule file with no rules in `folder`.
fn empty_rules(folder: PathBuf, exceptions: Vec<Exception>) -> RuleFile {
    let mut rf = RuleFile::new(folder);
    rf.exceptions = exceptions;
    rf
}

#[test]
fn exists_is_true_for_a_file_only() {
    let world = CheckWorld::real(real_ports(), None, real_report_ports());
    let dir = TempFolder::new("exists");
    let file = dir.0.join("tao.toml");
    fs::write(&file, RULE_FILE).unwrap();
    assert!((world.exists)(&file));
    assert!(!(world.exists)(&dir.0), "a folder is not a rule file");
    assert!(!(world.exists)(&dir.0.join("missing.toml")));
}

#[test]
fn read_reads_a_rule_file_from_disk() {
    let world = CheckWorld::real(real_ports(), None, real_report_ports());
    let dir = TempFolder::new("read");
    let file = dir.0.join("tao.toml");
    fs::write(&file, RULE_FILE).unwrap();
    let rule_file = (world.read)(&file).unwrap();
    let ids: Vec<&str> = rule_file.rules.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, vec!["lint-all"]);
}

#[test]
fn toplevel_and_rev_parse_of_a_missing_folder_are_errors() {
    let world = CheckWorld::real(real_ports(), None, real_report_ports());
    let dir = TempFolder::new("git-missing");
    let missing = dir.0.join("missing");
    assert!((world.toplevel)(&missing).is_err());
    assert!((world.rev_parse)(&missing, "HEAD").is_err());
}

#[test]
fn run_rules_of_a_rule_file_with_no_rules_is_empty() {
    let world = CheckWorld::real(real_ports(), None, real_report_ports());
    let dir = TempFolder::new("run");
    let checked = (world.run_rules)(&empty_rules(dir.0.clone(), Vec::new()), &dir.0, &[], None);
    assert!(checked.runs.is_empty());
    assert!(checked.engines.is_empty());
}

#[test]
fn build_report_with_no_base_counts_the_exception_in_force() {
    let world = CheckWorld::real(real_ports(), None, real_report_ports());
    let dir = TempFolder::new("report");
    let exception = Exception::new("lint-all", "old.rs", "legacy", "Bob, 2026-11-17");
    let report = (world.build_report)(&empty_rules(dir.0.clone(), vec![exception]), Vec::new(), None, Vec::new(), &ApprovalCheck::default())
        .unwrap();
    assert!(report.findings.is_empty());
    assert_eq!(report.exceptions_in_force, 1);
}
