use std::collections::hash_map::Entry;
use std::fmt;

use rustc_hash::{FxHashMap, FxHashSet};

use squawk_line_index::LineIndex;
use squawk_rowan::TextRange;

use crate::{Ignore, Rule, ignore::IgnoreKind};

#[derive(Debug)]
enum LineIgnore {
    All,
    Rules(FxHashSet<Rule>),
}

pub(crate) struct IgnoreIndex {
    line_to_ignored: FxHashMap<u32, LineIgnore>,
    file_ignored: FxHashSet<Rule>,
    ignore_all: bool,
    line_index: LineIndex,
}

impl fmt::Debug for IgnoreIndex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "IgnoreIndex:")?;
        let mut keys = self.line_to_ignored.keys().collect::<Vec<_>>();
        keys.sort();
        for line in keys {
            if let Some(ignored) = self.line_to_ignored.get(line) {
                writeln!(f, "  {line}: {ignored:?}")?;
            }
        }
        Ok(())
    }
}

impl IgnoreIndex {
    pub(crate) fn new(text: &str, ignores: &[Ignore]) -> Self {
        let line_index = LineIndex::new(text);
        let mut line_to_ignored: FxHashMap<u32, LineIgnore> = FxHashMap::default();
        let mut file_ignored: FxHashSet<Rule> = FxHashSet::default();
        let mut ignore_all = false;
        for ignore in ignores {
            match ignore.kind {
                IgnoreKind::File => {
                    if ignore.ignore_all {
                        ignore_all = true;
                    } else {
                        file_ignored.extend(ignore.violation_names.iter().copied());
                    }
                }
                IgnoreKind::Line => {
                    let line = line_index.line_col(ignore.range.start()).line;
                    if ignore.ignore_all {
                        line_to_ignored.insert(line, LineIgnore::All);
                    } else {
                        match line_to_ignored.entry(line) {
                            Entry::Occupied(mut entry) => match entry.get_mut() {
                                LineIgnore::All => {}
                                LineIgnore::Rules(rules) => {
                                    rules.extend(ignore.violation_names.iter().copied());
                                }
                            },
                            Entry::Vacant(entry) => {
                                entry.insert(LineIgnore::Rules(ignore.violation_names.clone()));
                            }
                        }
                    }
                }
            }
        }
        // TODO: we want to report unused ignores
        Self {
            line_to_ignored,
            file_ignored,
            ignore_all,
            line_index,
        }
    }

    pub(crate) fn contains(&self, range: TextRange, item: Rule) -> bool {
        if self.ignore_all || self.file_ignored.contains(&item) {
            return true;
        }
        // TODO: hmmm basically we want to ensure that either it's on the line before or it's inside the start of the node. we parse stuff so that the comment ends up inside the node :/
        let line = self.line_index.line_col(range.start()).line;
        for line in [line, line.saturating_sub(1)] {
            match self.line_to_ignored.get(&line) {
                Some(LineIgnore::All) => return true,
                Some(LineIgnore::Rules(set)) if set.contains(&item) => return true,
                Some(LineIgnore::Rules(_)) | None => {}
            }
        }
        false
    }
}
