#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BuiltinAm {
    Btree,
    Gin,
    Gist,
    Hash,
}

impl BuiltinAm {
    pub(crate) fn name(self) -> &'static str {
        match self {
            BuiltinAm::Btree => "btree",
            BuiltinAm::Gin => "gin",
            BuiltinAm::Gist => "gist",
            BuiltinAm::Hash => "hash",
        }
    }
}
