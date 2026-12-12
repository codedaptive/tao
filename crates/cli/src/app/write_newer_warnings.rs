use std::io::Write;

pub(crate) fn write_newer_warnings(engines: &[report::EngineVersion], err: &mut dyn Write) {
    let mut seen = Vec::new();
    for one in engines {
        if seen.contains(&one.engine) {
            continue;
        }
        seen.push(one.engine);
        let warning = match one.version.as_deref() {
            Some(v) => engines::newer_warning(one.engine, v).or_else(|| engines::older_warning(one.engine, v)),
            None => engines::unreadable_warning(one.engine),
        };
        if let Some(warning) = warning {
            let _ = writeln!(err, "{warning}");
        }
    }
}
