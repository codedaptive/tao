use super::change_kind::change_kind;
use ports::ChangedPath;

pub(super) fn changed_path(value: ccvcslib::ChangedPath) -> ChangedPath {
    ChangedPath {
        path: value.path,
        kind: change_kind(value.kind),
    }
}
