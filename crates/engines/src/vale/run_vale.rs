use super::{config_stop, is_vale_source, vale_filter, vale_wrapper, ValeConfig};
use crate::check_batched::check_batched;
use crate::entry::{entry_cmd, Entry, TempDir};
use crate::host::Host;
use crate::no_script::no_script;
use crate::parse_failed::parse_failed;
use crate::ran::ran;
use crate::repo_top::repo_top;
use crate::source_files::source_files;
use crate::types::{Hit, Stop};
use crate::under_only::under_only;
use crate::with_paths::with_paths;
use ports::{Cmd, Files};
use rules::{RelPath, Rule};
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

pub(crate) fn run_vale(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    let files = source_files(folder, is_vale_source, host.ports)?;
    if let Some(stop) = no_script(rule, &files) {
        return Err(stop);
    }
    let files = under_only(
        files.into_iter().filter(|file| rule.applies(&RelPath::from_path(file))).collect(),
        host.only,
    )?;
    let config = ValeConfig::read(&ran(&probe_cmd(entry, rule, folder, host.ports.files), host)?)?;
    let top = repo_top(folder, host.ports)?;
    if let Some(stop) = config_stop(&config, &rule.check, &top) {
        return Err(stop);
    }
    let style = rule.check.split_once('.').map_or(rule.check.as_str(), |(style, _)| style);
    let text = vale_wrapper(&config, style).map_err(|stderr| Stop::Failed { code: None, stderr })?;
    let temp = TempDir::write(host.ports.files, "vale", ".vale.ini", &text).map_err(|err| Stop::Failed {
        code: None,
        stderr: format!("cannot write the vale wrapper config: {err}"),
    })?;
    let mut cmd = entry_cmd(entry, OsStr::new(""), &[], None, folder, host.ports);
    let mut wrapper = OsString::from("--config=");
    wrapper.push(temp.path.join(".vale.ini"));
    cmd.args.extend([OsString::from(vale_filter(&rule.check)), wrapper, OsString::from("--")]);
    let paths: Vec<_> = files.into_iter().map(PathBuf::into_os_string).collect();
    let read = |_: &[OsString], out: &ports::Output| {
        if let Some(said) = (entry.unknown)(out, &rule.check) {
            return Err(Stop::UnknownCheck { said });
        }
        (entry.read)(out, &rule.check, folder, folder).map_err(|err| parse_failed(out, err))
    };
    let batches = check_batched(&paths, &|_, batch| with_paths(&cmd, batch), host, rule, &read)?;
    drop(temp);
    Ok(batches.into_iter().flatten().collect())
}

fn probe_cmd(entry: &Entry, rule: &Rule, folder: &Path, files: &dyn Files) -> Cmd {
    let config = rule.config.iter().map(|config| {
        let path = folder.join(config);
        let mut arg = OsString::from("--config=");
        arg.push(files.resolve_file(&path).unwrap_or(path));
        arg
    });
    Cmd {
        args: std::iter::once(OsString::from("--no-global")).chain(config).chain([OsString::from("ls-config")]).collect(),
        cwd: Some(folder.to_path_buf()),
        env_remove: vec![OsString::from("PWD")],
        ..Cmd::new(entry.program)
    }
}
