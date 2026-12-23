use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct Span {
    pub(crate) file_name: String,
    pub(crate) line_start: u32,
    pub(crate) column_start: u32,
    pub(crate) is_primary: bool,
}
