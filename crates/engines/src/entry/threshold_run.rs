use super::{param_why, threshold_of, Entry, Params, Reach, TempDir, TempFile, ThresholdRun};
use crate::is_file_at::is_file_at;
use crate::unreadable_why::unreadable_why;
use ports::{FileError, Files};
use rules::Rule;
use std::ffi::{OsStr, OsString};
use std::path::Path;

pub(crate) fn threshold_run<'a>(
    entry: &Entry,
    rule: &Rule,
    folder: &Path,
    files: &'a dyn Files,
) -> Result<Option<ThresholdRun<'a>>, String> {
    let Params::Thresholds { reach, .. } = entry.params else { return Ok(None) };
    let found = threshold_of(entry, &rule.check, &rule.params).map_err(|err| param_why(entry.name, err))?;
    let Some((threshold, n)) = found else { return Ok(None) };
    let setting = (threshold.setting)(n);
    let cannot = |err: FileError| format!("cannot write the {} threshold config: {err}", entry.name);
    let mut run = ThresholdRun { args: Vec::new(), env: Vec::new(), _file: None, _dir: None };
    if let (Some(option), Some(config)) = (entry.config, &rule.config) {
        run.args.push(joined(option, config));
    }
    match reach {
        Reach::Arg(flag) => run.args.push(joined(flag, &setting)),
        Reach::File { option, ext, own } => {
            if let Some(own) = own.filter(|_| rule.config.is_none()).map(|own| folder.join(own)) {
                if is_file_at(files, &own).map_err(|err| unreadable_why(&own, &err))? {
                    run.args.push(joined(option, own));
                }
            }
            let file = TempFile::write(files, entry.name, ext, &setting).map_err(cannot)?;
            run.args.push(joined(option, &file.path));
            run._file = Some(file);
        }
        Reach::Dir { env, file } => {
            let dir = TempDir::write(files, entry.name, file, &setting).map_err(cannot)?;
            run.env.push((env.into(), dir.path.clone().into()));
            run._dir = Some(dir);
        }
    }
    Ok(Some(run))
}

fn joined(option: &str, value: impl AsRef<OsStr>) -> OsString {
    let mut arg = OsString::from(option);
    arg.push(value);
    arg
}
