use super::gather_state::gather_state;
use super::json_controls::json_controls;
use super::write_usage_error::write_usage_error;
use crate::args::StateArgs;
use crate::home_files::{config_path, write_state_switch};
use crate::output::{state_json, state_text};
use crate::{InstallPaths, UsageError};
use engines::HOME_VAR;
use std::io::Write;
use std::path::Path;

pub(crate) fn run_state(
    args: &StateArgs,
    home: Option<&Path>,
    files: &dyn ports::Files,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    super::report_to::report_to(out, err, |out, err| state_body(args, home, files, out, err))
}

fn state_body(
    args: &StateArgs,
    home: Option<&Path>,
    files: &dyn ports::Files,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    let home = home.filter(|home| !home.as_os_str().is_empty());
    match *args {
        StateArgs::Show { json: false } => {
            let _ = out.write_all(state_text(&gather_state(home, files)).as_bytes());
            0
        }
        StateArgs::Show { json: true } => {
            let _ = writeln!(out, "{}", json_controls(&state_json(&gather_state(home, files)).to_string()));
            0
        }
        StateArgs::Set { on } => match home {
            Some(home) => set_recording(files, home, on, out, err),
            None => usage_error(
                err,
                format!("{HOME_VAR} is not set"),
                format!("Set {HOME_VAR} to your home folder, then run the command again."),
            ),
        },
    }
}

fn set_recording(files: &dyn ports::Files, home: &Path, on: bool, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    if let Err((stopped_at, why)) = write_state_switch(files, home, on) {
        return usage_error(
            err,
            format!("cannot set state in {}: {why}", config_path(home).display()),
            format!("fix or remove {}", stopped_at.display()),
        );
    }
    let _ = if on {
        writeln!(out, "recording on")
    } else {
        let state_folder = InstallPaths::under(home).state_dir;
        writeln!(out, "recording off: cctao check writes nothing under {}", state_folder.display())
    };
    0
}

fn usage_error(err: &mut dyn Write, what: String, fix: String) -> u8 {
    write_usage_error(err, &UsageError { what, fix });
    2
}
