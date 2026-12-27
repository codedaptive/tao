use std::path::PathBuf;

pub struct PerfFixture {
    pub name: &'static str,
    pub top: PathBuf,
    pub args: Vec<String>,
    pub engines: &'static [&'static str],
}
