use super::FakeRepo;
use ports::Oid;

impl FakeRepo {
    pub fn with_name(mut self, name: &str, id: Oid) -> Self {
        self.names.insert(name.into(), id);
        self
    }
}
