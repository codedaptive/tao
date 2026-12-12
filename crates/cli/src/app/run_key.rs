use super::fnv1a_64::fnv1a_64;
use crate::output::serde_name;
use engines::RuleRun;
use std::path::Path;

pub(crate) fn run_key(run: &RuleRun, folder: &Path, read: &dyn Fn(&Path) -> std::io::Result<Vec<u8>>) -> Option<String> {
    let mut ser = Vec::new();
    push_field(&mut ser, run.rule.as_bytes());
    push_field(&mut ser, serde_name(serde_json::to_value(run.engine)).as_bytes());
    for paths in [run.files.as_ref()?, run.reads.as_ref()?] {
        ser.extend_from_slice(&u64::try_from(paths.len()).ok()?.to_le_bytes());
        for path in paths {
            push_field(&mut ser, path.as_str().as_bytes());
            ser.extend_from_slice(&fnv1a_64(&read(&folder.join(path.as_str())).ok()?).to_le_bytes());
        }
    }
    Some(format!("{:016x}", fnv1a_64(&ser)))
}

fn push_field(ser: &mut Vec<u8>, bytes: &[u8]) {
    ser.extend_from_slice(&u64::try_from(bytes.len()).unwrap_or(u64::MAX).to_le_bytes());
    ser.extend_from_slice(bytes);
}
