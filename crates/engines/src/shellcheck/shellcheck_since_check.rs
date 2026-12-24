use crate::entry::{Since, Uses};

pub(super) const fn shellcheck_since_check(what: &'static str, version: &'static str) -> Since {
    Since { what, version, uses: Uses::Check(what) }
}
