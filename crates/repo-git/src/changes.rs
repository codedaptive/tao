use super::changed_path::changed_path;
use ports::Changes;

pub(super) fn changes(value: ccvcslib::Changes) -> Changes {
    Changes {
        paths: value.paths.into_iter().map(changed_path).collect(),
        patch: value.patch,
    }
}
