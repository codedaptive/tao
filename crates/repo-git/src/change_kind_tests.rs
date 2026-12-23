// codechi:test zut
use super::change_kind::change_kind;
use ccvcslib::ChangeKind as Git;
use ports::ChangeKind;

#[test]
fn maps_change_kind() {
    for (input, expected) in [
        (Git::Added, ChangeKind::Added),
        (Git::Changed, ChangeKind::Changed),
        (Git::Deleted, ChangeKind::Deleted),
        (Git::Renamed { from: "old".into() }, ChangeKind::Renamed { from: "old".into() }),
    ] {
        assert_eq!(change_kind(input), expected);
    }
}
