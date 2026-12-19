use crate::is_plain_name::is_plain_name;
use ports::FileError;

pub(crate) fn temp_name(stem: &str, pid: u32, n: u64, ext: Option<&str>) -> Result<String, FileError> {
    let mut name = format!("cctao-{stem}-{pid}-{n}");
    if let Some(ext) = ext {
        name.push('.');
        name.push_str(ext);
    }
    is_plain_name(&name).then_some(name).ok_or(FileError::Outside)
}
