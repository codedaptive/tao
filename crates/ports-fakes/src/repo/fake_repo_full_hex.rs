use ports::Oid;

pub(super) fn full_hex(id: &Oid) -> Option<Oid> {
    (matches!(id.0.len(), 40 | 64) && id.0.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| Oid(id.0.to_ascii_lowercase()))
}
