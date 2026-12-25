use crate::not_on_path_why::not_on_path_why;
use crate::types::Stop;

pub(crate) fn stop_text(stop: Stop) -> String {
    match stop {
        Stop::NotOnPath { program } => not_on_path_why(&program),
        Stop::Failed { stderr, .. } | Stop::FailedBuild { stderr, .. } => stderr,
        Stop::NotAvailable { why } | Stop::NoFiles { why } | Stop::NoCargoProject { why } => why,
        Stop::UnknownCheck { said } | Stop::NotListed { said } => said,
    }
}
