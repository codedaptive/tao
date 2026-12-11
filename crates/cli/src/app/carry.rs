//! `carry`: go on from what was read; what was not there or refused stays as it is.
//! Covered by carry_tests.rs.

use crate::output::Seen;

/// `then` of what was read; what was not there or refused, as it is.
pub(super) fn carry<T, U>(seen: Seen<T>, then: impl FnOnce(T) -> Seen<U>) -> Seen<U> {
    match seen {
        Seen::Read(read) => then(read),
        Seen::Missing => Seen::Missing,
        Seen::NotRead(why) => Seen::NotRead(why),
    }
}
