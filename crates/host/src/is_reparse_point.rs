pub fn is_reparse_point(attributes: u32) -> bool {
    attributes & 0x400 != 0
}
