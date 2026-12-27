use crate::look_why::LookWhy;
use std::fmt::{self, Display, Formatter};

impl Display for LookWhy {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::ReparsePoint => "is a reparse point",
            Self::SymbolicLink => "is a symbolic link",
            Self::NotAFolder => "is not a folder",
            Self::NotAFile => "is not a file",
            Self::ReachesNothing => "is a link that reaches nothing",
        })
    }
}
