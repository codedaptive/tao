use std::io::Write;

pub(crate) struct EscapedWriter<'a> {
    pub(super) inner: &'a mut dyn Write,
}
