use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct Code {
    pub(crate) code: String,
}
