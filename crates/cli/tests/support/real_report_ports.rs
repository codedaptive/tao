pub fn real_report_ports() -> &'static report::ReportPorts<'static> {
    let ports = super::real_ports::real_ports();
    Box::leak(Box::new(report::ReportPorts {
        repo: ports.repo,
        files: ports.files,
        clock: super::real_clock::real_clock(),
    }))
}
