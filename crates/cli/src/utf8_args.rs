use crate::UsageError;
use std::ffi::OsString;

pub fn utf8_args(args: impl IntoIterator<Item = OsString>) -> Result<Vec<String>, UsageError> {
    args.into_iter()
        .enumerate()
        .map(|(index, arg)| {
            arg.into_string().map_err(|_| {
                let n = index + 1;
                UsageError {
                    what: format!("argument {n} is not valid UTF-8"),
                    fix: format!(
                        "Give argument {n} as UTF-8 text (rename a file whose name is not UTF-8), then run the command again."
                    ),
                }
            })
        })
        .collect()
}
