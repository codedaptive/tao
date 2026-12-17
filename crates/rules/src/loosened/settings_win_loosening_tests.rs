// codechi:test zut
use crate::{Approvals, ApprovalsBy, Loosening, LooseningKind, RuleFile, SettingsWin, loosened};
use std::path::PathBuf;

#[test]
fn settings_win_changes_are_listed_in_both_directions_after_approvals() {
    let changed = |before: &str, after: &str| Loosening {
        kind: LooseningKind::SettingsWinChanged,
        about: "settings_win".into(),
        before: Some(before.into()),
        after: Some(after.into()),
    };
    let rows = [
        ("project to tao", SettingsWin::Project, SettingsWin::Tao, false, vec![changed("project", "tao")]),
        ("tao to project", SettingsWin::Tao, SettingsWin::Project, false, vec![changed("tao", "project")]),
        ("project unchanged", SettingsWin::Project, SettingsWin::Project, false, vec![]),
        ("tao unchanged", SettingsWin::Tao, SettingsWin::Tao, false, vec![]),
        ("after approvals", SettingsWin::Project, SettingsWin::Tao, true, vec![
            Loosening { kind: LooseningKind::ApprovalsWeakened, about: "approvals".into(), before: Some("signature".into()), after: Some("author".into()) },
            changed("project", "tao"),
        ]),
    ];
    for (name, before, after, approvals, expected) in rows {
        let mut base = RuleFile::new(PathBuf::from("."));
        let mut now = RuleFile::new(PathBuf::from("."));
        base.settings_win = before;
        now.settings_win = after;
        if approvals {
            base.approvals = Some(Approvals { by: ApprovalsBy::Signature });
            now.approvals = Some(Approvals { by: ApprovalsBy::Author });
        }
        assert_eq!(loosened(&base, &now), expected, "{name}");
    }
}
