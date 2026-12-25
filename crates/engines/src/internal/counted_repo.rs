pub(crate) struct CountedRepo {
    pub(crate) inner: ports_fakes::FakeRepo,
    pub(crate) listings: std::cell::Cell<usize>,
    pub(crate) untracked: std::cell::Cell<usize>,
}
