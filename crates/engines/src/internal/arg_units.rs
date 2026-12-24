use std::ffi::OsStr;

pub(crate) fn arg_units(arg: &OsStr) -> usize {
    let text = arg.to_string_lossy();
    let quoted = text.is_empty() || text.contains([' ', '\t']);
    let mut units = 0;
    let mut backslashes = 0;
    for unit in text.encode_utf16() {
        units += 1;
        if unit == u16::from(b'\\') {
            backslashes += 1;
            continue;
        }
        if unit == u16::from(b'"') {
            units += backslashes + 1;
        }
        backslashes = 0;
    }
    if quoted { units + backslashes + 2 } else { units }
}
