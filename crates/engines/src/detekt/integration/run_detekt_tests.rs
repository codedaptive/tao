// codechi:test zit
use crate::detekt::{run_detekt, DETEKT};
use crate::entry::TempDir;
use crate::host::Host;
use rules::{RelPath, RuleFile};
use std::cell::Cell;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

#[path = "../../../tests/support/git.rs"]
mod git_support;

struct TempRepo(TempDir<'static>);

impl Drop for TempRepo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(self.0.path.join(".git"));
    }
}

#[test]
fn run_detekt_counts_the_matching_report_and_stderr_without_console() {
    let repo = TempRepo(TempDir::write(&host::Disk, "detekt-repo", "Demo.kt", "fun demo() = 42\n").unwrap());
    let folder = repo.0.path.canonicalize().unwrap();
    git_support::git(&folder, &["init", "-q"], b"");
    let program = TempDir::write(&host::Disk, "detekt-program", "detekt", r##"#!/bin/sh
printf 'console\n'
printf 'warn\n' >&2
for arg in "$@"; do
    case "$arg" in
        sarif:*)
            cat > "${arg#sarif:}" <<'SARIF'
{"runs":[{"results":[{"ruleId":"detekt.style.MagicNumber","locations":[{"physicalLocation":{"artifactLocation":{"uri":"Demo.kt"}}}]},{"ruleId":"detekt.style.UnusedPrivateMember","locations":[{"physicalLocation":{"artifactLocation":{"uri":"Demo.kt"}}}]}]}]}
SARIF
            ;;
    esac
done
exit 2
"##).unwrap();
    let executable = program.path.join("detekt");
    fs::set_permissions(&executable, fs::Permissions::from_mode(0o755)).unwrap();
    let run = |cmd: &procio::Cmd| {
        let mut cmd = cmd.clone();
        cmd.program = executable.clone().into_os_string();
        procio::run(&cmd, &host::SystemClock::default())
    };
    let raw_chars = Cell::new(None);
    let skipped = Cell::new(Vec::new());
    let host = Host { ports: crate::disk_ports::disk_ports(), run: &run, on_path: &|_| true, raw_chars: &raw_chars, skipped: &skipped, uncertain: &Default::default(), base: None, only: &[], settings: &[] };
    let file = RuleFile::parse(
        "version = 1\n[[rule]]\nid = \"magic\"\nengine = \"detekt\"\ncheck = \"MagicNumber\"\nfix = \"f\"\n",
        Path::new("."),
    ).unwrap();
    let hits = run_detekt(&DETEKT, &file.rules[0], &folder, &host).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].path, RelPath::new("Demo.kt"));
    assert_eq!(raw_chars.get(), Some(116));
}
