#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Stop {
    NotAvailable { why: String },
    NotOnPath { program: String },
    Failed { code: Option<i32>, stderr: String },
    FailedBuild { code: Option<i32>, stderr: String, errors: Vec<String> },
    UnknownCheck { said: String },
    NotListed { said: String },
    NoFiles { why: String },
    NoCargoProject { why: String },
}
