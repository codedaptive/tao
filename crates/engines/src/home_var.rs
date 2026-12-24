use crate::var_names::{HOME, USERPROFILE};

pub const HOME_VAR: &str = if cfg!(windows) { USERPROFILE } else { HOME };
