// codechi:test zut
use super::apply_install::apply_install;
use crate::{InstallPlan, RecordEntry};
use ports::{FileError, FileKind, Files};
use ports_fakes::{FakeFiles, FilesOp};
use std::path::Path;

#[test]
fn apply_install_creates_and_records_missing_folders() {
    let home = Path::new("/nonexistent-cctao-zut/home");
    let exe = home.join("cctao-exe");
    let plan = InstallPlan {
        place: Some(home.join(".local/bin/cctao")),
        skills: vec![home.join(".claude/skills/cctao/SKILL.md")],
        notes: vec![],
    };
    for (case, fails) in [("made", false), ("make dir fails", true)] {
        let mut files = FakeFiles::new().with_folder(home).with_folder(home.join(".claude")).with_file(&exe, b"binary");
        if fails {
            files = files.with_failing_call(FilesOp::MakeDir, 1, FileError::Other("denied".into()));
        }
        let mut placed = Vec::new();
        let result = apply_install(&files, &plan, &exe, &mut placed, &mut Vec::new());
        if fails {
            assert_eq!(
                result.expect_err(case).to_string(),
                format!("{}: denied", home.join(".local").display()),
                "{case}"
            );
            assert!(placed.is_empty(), "{case}: {placed:?}");
        } else {
            assert!(result.is_ok(), "{case}: {result:?}");
            assert_eq!(
                placed,
                vec![
                    RecordEntry::Dir("/nonexistent-cctao-zut/home/.local".into()),
                    RecordEntry::Dir("/nonexistent-cctao-zut/home/.local/bin".into()),
                    RecordEntry::File("/nonexistent-cctao-zut/home/.local/bin/cctao".into()),
                    RecordEntry::Dir("/nonexistent-cctao-zut/home/.claude/skills".into()),
                    RecordEntry::Dir("/nonexistent-cctao-zut/home/.claude/skills/cctao".into()),
                    RecordEntry::File("/nonexistent-cctao-zut/home/.claude/skills/cctao/SKILL.md".into()),
                ],
                "{case}"
            );
            for folder in [
                "/nonexistent-cctao-zut/home/.local",
                "/nonexistent-cctao-zut/home/.local/bin",
                "/nonexistent-cctao-zut/home/.claude/skills",
                "/nonexistent-cctao-zut/home/.claude/skills/cctao",
            ] {
                assert_eq!(files.read_info(Path::new(folder)).unwrap().kind, FileKind::Folder, "{case}: {folder}");
            }
        }
    }
}
