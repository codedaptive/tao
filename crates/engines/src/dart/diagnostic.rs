#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Diagnostic {
    pub(crate) code: String,
    pub(crate) path: String,
    pub(crate) number: u32,
    pub(crate) col: u32,
    pub(crate) what: String,
}
