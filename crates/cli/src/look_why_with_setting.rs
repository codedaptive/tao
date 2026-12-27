use crate::look_why::LookWhy;
use rules::HomeSetting;

impl LookWhy {
    pub(crate) fn with_setting(self, setting: HomeSetting) -> String {
        match self {
            Self::ReparsePoint | Self::SymbolicLink => format!("{self} (override: {})", setting.name()),
            Self::NotAFolder | Self::NotAFile | Self::ReachesNothing => self.to_string(),
        }
    }
}
