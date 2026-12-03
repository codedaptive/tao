//! `new_approver`: whether a covered exception names an approver its base exceptions do not.

use crate::{Exception, approver_email};

/// True when `later`'s approver is new (SPEC-rules WO-rules-10, which exceptions are checked): `coverers`, the base
/// exceptions that cover `later`, are not empty, `later`'s `approved` names an email, and none of them names that
/// email, compared with ASCII case ignored. A coverer whose `approved` holds no email names none. A `later` with no
/// email is not a new approver: under `[approvals]` it is a Problem of its own.
pub(super) fn new_approver(coverers: &[&Exception], later: &Exception) -> bool {
    let Some(email) = approver_email(&later.approved) else {
        return false;
    };
    !coverers.is_empty()
        && !coverers
            .iter()
            .any(|earlier| approver_email(&earlier.approved).is_some_and(|had| had.eq_ignore_ascii_case(email)))
}
