use super::{fill_params, param_why, split_count_params, CountMode};
use serde::Serialize;

pub(crate) fn fill_count_rule<P: Serialize>(
    yaml: &str,
    params: &P,
    check: &str,
) -> Result<(Option<CountMode>, String), String> {
    let (mode, rest) = split_count_params(params, check)?;
    let filled = fill_params(yaml, &rest).map_err(|err| param_why(err, check))?;
    Ok((mode, filled))
}
