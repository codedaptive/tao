use crate::SettingsWin;

#[test]
fn default_is_project() {
    assert_eq!(SettingsWin::default(), SettingsWin::Project);
}
