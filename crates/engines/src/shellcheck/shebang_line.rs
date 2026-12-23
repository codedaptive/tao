const MAX_LINE: usize = 256;

pub(crate) fn shebang_line(head: &[u8]) -> Option<&[u8]> {
    head.split(|&b| b == b'\n').next().filter(|line| line.len() <= MAX_LINE)
}
