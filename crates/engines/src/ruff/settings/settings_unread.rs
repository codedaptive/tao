use super::project_settings_of;
use crate::held_text::held_text;
use crate::unreadable_why::unreadable_why;
use ports::{FileError, Files};
use std::cell::RefCell;
use std::path::Path;

pub(crate) fn settings_unread(path: &Path, files: &dyn Files) -> Option<String> {
    let unread = RefCell::new(None);
    let _ = project_settings_of(path, &|file| match held_text(file, files) {
        Ok(text) => text.ok_or(FileError::NotFound),
        Err(err) => {
            unread.borrow_mut().get_or_insert_with(|| unreadable_why(file, &err));
            Err(err)
        }
    });
    unread.into_inner()
}
