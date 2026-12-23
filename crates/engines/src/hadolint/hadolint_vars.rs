use std::ffi::OsString;

pub(crate) fn hadolint_vars(names: impl IntoIterator<Item = OsString>) -> Vec<OsString> {
    names.into_iter().filter(|name| name.as_encoded_bytes().starts_with(b"HADOLINT_")).collect()
}
