use crate::failed::failed;
use crate::types::Stop;
use std::cell::RefCell;

pub(crate) fn refuse_unread(unread: &RefCell<Option<String>>) -> Result<(), Stop> {
    unread.take().map_or(Ok(()), |why| Err(failed(why)))
}
