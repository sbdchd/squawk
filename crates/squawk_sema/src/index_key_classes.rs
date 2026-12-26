use std::range::Range;

use rustc_hash::FxHashMap;

use crate::ir::{IndexId, OperatorClassId};

#[derive(Default)]
pub(crate) struct IndexKeyClasses {
    classes: Vec<Option<OperatorClassId>>,
    by_index: FxHashMap<IndexId, Range<usize>>,
}

impl IndexKeyClasses {
    pub(crate) fn insert(
        &mut self,
        index: IndexId,
        classes: impl IntoIterator<Item = Option<OperatorClassId>>,
    ) {
        let start = self.classes.len();
        self.classes.extend(classes);
        let range = Range::from(start..self.classes.len());
        self.by_index.insert(index, range);
    }

    pub(crate) fn share(&mut self, from: IndexId, to: IndexId) {
        if let Some(&range) = self.by_index.get(&from) {
            self.by_index.insert(to, range);
        }
    }

    pub(crate) fn get(&self, index: IndexId) -> Option<&[Option<OperatorClassId>]> {
        let &range = self.by_index.get(&index)?;
        Some(&self.classes[range])
    }
}
