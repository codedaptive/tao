use super::oid::oid;
use ports::NestedPin;

pub(super) fn nested_pin(value: ccvcslib::NestedPin) -> NestedPin {
    NestedPin {
        path: value.path,
        revision: oid(value.revision),
    }
}
