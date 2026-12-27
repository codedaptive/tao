use super::escaped_writer::EscapedWriter;
use crate::home_files::UserConfig;
use crate::refusal_overrides::RefusalOverrides;
use std::io::Write;
use std::path::Path;

pub(crate) fn overrides_of(
    config: &Result<UserConfig, String>,
    file: &Path,
    untrusted: Option<String>,
    err: &mut dyn Write,
) -> Result<RefusalOverrides, String> {
    let Ok(config) = config else { return Ok(RefusalOverrides::default()) };
    let mut err = EscapedWriter { inner: err };
    if let Some(why) = untrusted {
        if !config.overrides_table {
            return Ok(RefusalOverrides::default());
        }
        let _ = writeln!(err, "cctao: overrides in {} not applied: {why}", file.display());
        return Err(why);
    }
    for problem in &config.override_problems {
        let _ = writeln!(err, "cctao: {}: {problem}", file.display());
    }
    Ok(config.overrides)
}
