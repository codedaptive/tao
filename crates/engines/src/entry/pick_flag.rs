use super::Pick;

impl Pick {
    pub fn flag(&self, check: &str) -> Option<&'static str> {
        match *self {
            Pick::Arg(flag) => Some(flag),
            Pick::ArgBut { but, but_flag, .. } if check == but => Some(but_flag),
            Pick::ArgBut { flag, .. } => Some(flag),
            Pick::File(_) | Pick::None => None,
        }
    }
}
