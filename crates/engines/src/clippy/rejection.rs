#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Rejection {
    Output(&'static str),
    Check(String),
    FailedBuild(Vec<String>),
}
