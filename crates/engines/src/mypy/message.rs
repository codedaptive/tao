use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct Message {
    pub(crate) file: String,
    pub(crate) line: i64,
    pub(crate) column: i64,
    pub(crate) message: String,
    pub(crate) code: Option<String>,
    pub(crate) severity: String,
}
