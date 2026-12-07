//! `LastLine`: the fields `cctao state` reads from a log's last line. Data only, with no behaviour; covered by
//! state_text_tests.rs and state_json_tests.rs.

/// The two fields `cctao state` reads from a log's last line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LastLine {
    pub time: String,
    pub folder: String,
}
