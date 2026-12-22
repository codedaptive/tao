use crate::base_copy_guard::BaseCopyGuard;
use ports::Files;

impl<'a> BaseCopyGuard<'a> {
    pub(crate) fn new(files: &'a dyn Files) -> Self {
        Self { links: Vec::new(), copy: None, files }
    }
}
