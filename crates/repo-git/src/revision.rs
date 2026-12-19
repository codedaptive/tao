use ccvcslib::Revision;
use ports::Oid;

pub(super) fn revision(value: &Oid) -> Revision {
    Revision(value.0.clone())
}
