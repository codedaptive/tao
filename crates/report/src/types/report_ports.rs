pub struct ReportPorts<'a> {
    pub repo: &'a dyn ports::Repo,
    pub files: &'a dyn ports::Files,
    pub clock: &'a dyn ports::Clock,
}
