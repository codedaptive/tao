use crate::types::env_name_starts_with;
use crate::var_names::HADOLINT_PREFIX;
use std::ffi::OsString;

pub(crate) fn hadolint_vars(names: impl IntoIterator<Item = OsString>) -> Vec<OsString> {
    names.into_iter().filter(|name| env_name_starts_with(name, HADOLINT_PREFIX, cfg!(windows))).collect()
}
