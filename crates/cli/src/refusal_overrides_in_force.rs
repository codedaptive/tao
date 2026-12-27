use crate::refusal_overrides::RefusalOverrides;
use rules::HomeSetting;

impl RefusalOverrides {
    pub(crate) fn in_force(&self) -> Vec<&'static str> {
        HomeSetting::ALL.into_iter().filter(|&setting| self.has(setting)).map(HomeSetting::name).collect()
    }
}
