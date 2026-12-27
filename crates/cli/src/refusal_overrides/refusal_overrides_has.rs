use super::RefusalOverrides;
use rules::HomeSetting;

impl RefusalOverrides {
    pub(crate) fn has(&self, setting: HomeSetting) -> bool {
        self.bits & (1 << setting as u8) != 0
    }
}
