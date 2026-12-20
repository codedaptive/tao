use super::{Code, Span};
use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct Message {
    pub(crate) message: String,
    #[serde(default)]
    pub(crate) level: String,
    pub(crate) code: Option<Code>,
    pub(crate) spans: Vec<Span>,
}
