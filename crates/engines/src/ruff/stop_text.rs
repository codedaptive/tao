//! `stop_text`: the text a `Stop` carries, for the ruff settings runs that report it as a reason.

use crate::not_on_path_why::not_on_path_why;
use crate::types::Stop;

/// The text of `stop`. `ran` gives only `NotOnPath` and `Failed`; the other arms keep the match whole with the text
/// each carries.
pub(crate) fn stop_text(stop: Stop) -> String {
    match stop {
        Stop::NotOnPath { program } => not_on_path_why(&program),
        Stop::Failed { stderr, .. } => stderr,
        Stop::NotAvailable { why } | Stop::NoFiles { why } | Stop::NoCargoProject { why } => why,
        Stop::UnknownCheck { said } | Stop::NotListed { said } => said,
    }
}
