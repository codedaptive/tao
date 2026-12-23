use super::Scope;

impl Scope {
    pub fn excludes_every_path(&self) -> bool {
        self.excludes_all
    }
}
