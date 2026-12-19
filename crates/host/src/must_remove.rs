use std::io;

pub(crate) fn must_remove(written: &io::Result<()>) -> bool {
    written.is_err()
}
