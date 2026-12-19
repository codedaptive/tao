use ccvcslib::Revision;
use ports::Oid;

pub(super) fn oid(value: Revision) -> Oid {
    Oid(value.0)
}
