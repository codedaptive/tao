use super::RefusalOverrides;
use rules::HomeSetting;

impl RefusalOverrides {
    pub(crate) fn set(&mut self, setting: HomeSetting) {
        self.bits |= 1 << setting as u8;
    }
}
