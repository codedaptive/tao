//! `run_key`: a rule run's key in the session store, from its rule, its engine and the files it checked.

use super::fnv1a_64::fnv1a_64;
use crate::output::serde_name;
use engines::RuleRun;
use std::path::Path;

/// The run's key: 16 lowercase hex digits, the FNV-1a 64 hash of the run's rule id, its engine's serde name, then each
/// file of `run.files` in order as its path and the FNV-1a 64 hash of its contents, read by `read` at `folder` joined
/// with the path (the paths are relative to the rule file's folder). Each field is written as its byte length (8 bytes,
/// little-endian) then its bytes, and each file's hash as its 8 little-endian bytes, so no character in a path can make
/// two runs' fields read the same. The folder and the check's parameters are not in the key. `None` when the files are
/// not known (`run.files` is `None`; nothing is read) or any of them cannot be read: such a run is counted as new.
pub(crate) fn run_key(run: &RuleRun, folder: &Path, read: &dyn Fn(&Path) -> std::io::Result<Vec<u8>>) -> Option<String> {
    let files = run.files.as_ref()?;
    let mut ser = Vec::new();
    push_field(&mut ser, run.rule.as_bytes());
    push_field(&mut ser, serde_name(serde_json::to_value(run.engine)).as_bytes());
    for file in files {
        push_field(&mut ser, file.as_str().as_bytes());
        ser.extend_from_slice(&fnv1a_64(&read(&folder.join(file.as_str())).ok()?).to_le_bytes());
    }
    Some(format!("{:016x}", fnv1a_64(&ser)))
}

/// Appends `bytes`' length as 8 little-endian bytes, then `bytes`.
fn push_field(ser: &mut Vec<u8>, bytes: &[u8]) {
    ser.extend_from_slice(&u64::try_from(bytes.len()).unwrap_or(u64::MAX).to_le_bytes());
    ser.extend_from_slice(bytes);
}
