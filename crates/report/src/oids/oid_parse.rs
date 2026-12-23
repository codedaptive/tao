//! `Oid::parse`: the only public way to make an `Oid`.

use crate::Oid;

impl Oid {
    pub fn parse(text: &str) -> Option<Oid> {
        ccvcslib_text::is_full_revision_id(text).then(|| Oid(text.to_ascii_lowercase()))
    }
}
