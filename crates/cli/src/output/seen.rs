//! `Seen`: what a look at one file or folder under the home folder found. Data only, with no behaviour; covered by
//! state_text_tests.rs and state_json_tests.rs.

/// What a look at one file or folder found: not there, there but refused or unreadable (with why), or its facts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Seen<T> {
    Missing,
    NotRead(String),
    Read(T),
}
