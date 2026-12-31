use std::io::Write;

pub(super) fn worker_jobs(vars: &engines::EnvVars, err: &mut dyn Write) -> Option<usize> {
    let value = vars.get("CCTAO_JOBS")?;
    let jobs = value
        .to_str()
        .filter(|text| text.bytes().all(|byte| byte.is_ascii_digit()))
        .and_then(|text| text.parse::<usize>().ok())
        .filter(|&jobs| jobs > 0);
    if jobs.is_none() {
        let _ = writeln!(err, "cctao: warning: CCTAO_JOBS must be a positive integer; using engine defaults");
    }
    jobs
}
