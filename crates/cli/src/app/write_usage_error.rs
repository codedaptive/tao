use crate::UsageError;
use std::io::Write;

pub fn write_usage_error(err: &mut dyn Write, e: &UsageError) {
    let _ = writeln!(err, "cctao: {}\nnext: {}", e.what, e.fix);
}
