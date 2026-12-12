use crate::entry::{Since, Uses};

pub(super) const fn check(what: &'static str, version: &'static str) -> Since {
    Since { what, version, uses: Uses::Check(what) }
}
