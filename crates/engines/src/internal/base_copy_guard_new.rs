use crate::base_copy_guard::BaseCopyGuard;
use ports::Files;
use std::io::Write;

impl<'a> BaseCopyGuard<'a> {
    pub(crate) fn new(files: &'a dyn Files, sink: &'a mut dyn Write) -> Self {
        Self { links: Vec::new(), copy: None, files, sink }
    }
}
