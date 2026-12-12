pub(crate) fn detekt_raw_chars(counted: Option<usize>, console: &[u8]) -> Option<usize> {
    counted.map(|total| total.saturating_sub(String::from_utf8_lossy(console).chars().count()))
}
