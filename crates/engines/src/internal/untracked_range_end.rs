pub(crate) fn untracked_range_end(lines: usize) -> Option<u32> {
    u32::try_from(lines.checked_add(1)?).ok()
}
