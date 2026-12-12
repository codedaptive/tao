pub(crate) struct Line<'a> {
    pub(crate) path: &'a str,
    pub(crate) line: u32,
    pub(crate) col: u32,
    pub(crate) what: &'a str,
    pub(crate) rule: &'a str,
}
