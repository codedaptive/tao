use super::command_line_units;
use ports::Cmd;

pub(crate) const COMMAND_LINE_LIMIT: usize = 32_767;

pub(crate) fn command_line_fits(cmd: &Cmd) -> bool {
    command_line_units(&cmd.program, &cmd.args) < COMMAND_LINE_LIMIT
}
