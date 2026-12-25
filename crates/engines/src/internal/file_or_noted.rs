use crate::unreadable_why::unreadable_why;
use ports::FileError;
use std::cell::RefCell;
use std::path::Path;

pub(crate) fn file_or_noted(found: Result<bool, FileError>, path: &Path, unread: &RefCell<Option<String>>) -> bool {
    found.unwrap_or_else(|err| {
        unread.borrow_mut().get_or_insert_with(|| unreadable_why(path, &err));
        false
    })
}
