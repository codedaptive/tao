const BINARY_SPAN: usize = 8000;

pub(crate) fn is_binary_span(bytes: &[u8]) -> bool {
    bytes[..bytes.len().min(BINARY_SPAN)].contains(&0)
}
