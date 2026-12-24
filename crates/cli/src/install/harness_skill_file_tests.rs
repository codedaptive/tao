// codechi:test zut

use std::path::{Path, PathBuf};

use super::Harness;

#[test]
fn the_skill_file_is_under_the_folder_in_base() {
    for (case, harness, base, expected) in [
        ("Claude", Harness::Claude, "/home/ann", "/home/ann/.claude/skills/cctao/SKILL.md"),
        ("Codex", Harness::Codex, "base", "base/.codex/skills/cctao/SKILL.md"),
        ("Grok", Harness::Grok, "/work/project", "/work/project/.grok/skills/cctao/SKILL.md"),
    ] {
        assert_eq!(harness.skill_file(Path::new(base)), PathBuf::from(expected), "{case}");
    }
}
