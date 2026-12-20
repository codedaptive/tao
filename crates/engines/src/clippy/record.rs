use super::Message;
use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct Record {
    pub(crate) reason: String,
    pub(crate) message: Option<Message>,
    pub(crate) success: Option<bool>,
}
