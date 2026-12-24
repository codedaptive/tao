use crate::var_names::HADOLINT_PREFIX;
use std::ffi::OsString;

pub(crate) fn hadolint_vars(names: impl IntoIterator<Item = OsString>) -> Vec<OsString> {
    names.into_iter().filter(|name| name.as_encoded_bytes().starts_with(HADOLINT_PREFIX.as_bytes())).collect()
}
