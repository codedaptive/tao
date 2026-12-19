pub(crate) fn reopen_followed(attributes: u32) -> bool {
    attributes & 0x400 != 0
}
