use super::shellcheck_since_below_2200::SHELLCHECK_SINCE_BELOW_2200;
use super::shellcheck_since_from_2200::SHELLCHECK_SINCE_FROM_2200;
use crate::entry::Since;

pub(crate) const SHELLCHECK_SINCE: &[Since] = &{
    let first = SHELLCHECK_SINCE_BELOW_2200;
    let rest = SHELLCHECK_SINCE_FROM_2200;
    let mut rows = [first[0]; SHELLCHECK_SINCE_BELOW_2200.len() + SHELLCHECK_SINCE_FROM_2200.len()];
    let mut i = 0;
    while i < rows.len() {
        rows[i] = if i < first.len() { first[i] } else { rest[i - first.len()] };
        i += 1;
    }
    rows
};
