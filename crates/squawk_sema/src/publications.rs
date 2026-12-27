use rustc_hash::FxHashMap;
use smallvec::SmallVec;
use squawk_syntax::ast::{self, NameLike};

use crate::interner::Name;
use crate::ir::{PublicationId, TableId};
use crate::lower::attribute_bool;
use crate::sema_error::PublishedAction;

#[derive(Default)]
pub(crate) struct Publications {
    pub(crate) states: FxHashMap<PublicationId, PublicationState>,
    pub(crate) tables: Vec<PublicationEntry>,
}

pub(crate) enum PublicationUndo {
    State {
        publication: PublicationId,
        previous: Option<PublicationState>,
    },
    TablesAdded {
        len: usize,
    },
    TablesRemoved {
        indices: SmallVec<[usize; 4]>,
        entries: Vec<PublicationEntry>,
    },
    Renamed {
        from: PublicationId,
        to: PublicationId,
    },
}

impl Publications {
    pub(crate) fn insert_state(
        &mut self,
        publication: PublicationId,
        state: PublicationState,
    ) -> PublicationUndo {
        let previous = self.states.insert(publication, state);
        PublicationUndo::State {
            publication,
            previous,
        }
    }

    pub(crate) fn update_state(
        &mut self,
        publication: PublicationId,
        update: impl FnOnce(&mut PublicationState),
    ) -> Option<PublicationUndo> {
        let state = self.states.get_mut(&publication)?;
        let previous = state.clone();
        update(state);
        Some(PublicationUndo::State {
            publication,
            previous: Some(previous),
        })
    }

    pub(crate) fn add_tables(
        &mut self,
        entries: impl IntoIterator<Item = PublicationEntry>,
    ) -> PublicationUndo {
        let len = self.tables.len();
        self.tables.extend(entries);
        PublicationUndo::TablesAdded { len }
    }

    pub(crate) fn remove_tables(
        &mut self,
        mut remove: impl FnMut(&PublicationEntry) -> bool,
    ) -> PublicationUndo {
        let indices: SmallVec<[usize; 4]> = self
            .tables
            .iter()
            .enumerate()
            .filter(|(_, entry)| remove(entry))
            .map(|(index, _)| index)
            .collect();
        let mut entries = Vec::with_capacity(indices.len());
        for &index in indices.iter().rev() {
            entries.push(self.tables.remove(index));
        }
        entries.reverse();
        PublicationUndo::TablesRemoved { indices, entries }
    }

    pub(crate) fn rename(&mut self, from: PublicationId, to: PublicationId) -> PublicationUndo {
        self.move_publication(from, to);
        PublicationUndo::Renamed { from, to }
    }

    pub(crate) fn undo(&mut self, undo: PublicationUndo) {
        match undo {
            PublicationUndo::State {
                publication,
                previous: Some(previous),
            } => {
                self.states.insert(publication, previous);
            }
            PublicationUndo::State {
                publication,
                previous: None,
            } => {
                self.states.remove(&publication);
            }
            PublicationUndo::TablesAdded { len } => self.tables.truncate(len),
            PublicationUndo::TablesRemoved { indices, entries } => {
                for (index, entry) in indices.into_iter().zip(entries) {
                    self.tables.insert(index, entry);
                }
            }
            PublicationUndo::Renamed { from, to } => self.move_publication(to, from),
        }
    }

    fn move_publication(&mut self, from: PublicationId, to: PublicationId) {
        if let Some(state) = self.states.remove(&from) {
            self.states.insert(to, state);
        }
        for entry in &mut self.tables {
            if entry.publication == from {
                entry.publication = to;
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum PublicationTarget {
    Table(TableId),
    Schema(Name),
}

#[derive(Clone)]
pub(crate) struct PublicationEntry {
    pub(crate) publication: PublicationId,
    pub(crate) target: PublicationTarget,
    pub(crate) filter_columns: SmallVec<[Name; 2]>,
    pub(crate) filtered: bool,
    pub(crate) columns: Option<SmallVec<[Name; 4]>>,
}

#[derive(Clone)]
pub(crate) struct PublicationState {
    pub(crate) all_tables: bool,
    pub(crate) except: SmallVec<[TableId; 2]>,
    pub(crate) publishes: PublishedActions,
    pub(crate) via_root: bool,
}

#[derive(Clone, Copy)]
pub(crate) struct PublicationOptions {
    pub(crate) publishes: Option<PublishedActions>,
    pub(crate) via_root: Option<bool>,
}

#[derive(Clone, Copy)]
pub(crate) struct PublishedActions {
    pub(crate) update: bool,
    pub(crate) delete: bool,
}

impl PublicationState {
    pub(crate) fn publishes(&self, action: PublishedAction) -> bool {
        match action {
            PublishedAction::Update => self.publishes.update,
            PublishedAction::Delete => self.publishes.delete,
        }
    }

    pub(crate) fn set_options(&mut self, options: PublicationOptions) {
        if let Some(publishes) = options.publishes {
            self.publishes = publishes;
        }
        if let Some(via_root) = options.via_root {
            self.via_root = via_root;
        }
    }
}

impl PublicationOptions {
    pub(crate) fn parse(list: &ast::AttributeList) -> PublicationOptions {
        let mut options = PublicationOptions {
            publishes: None,
            via_root: None,
        };
        for option in list.attribute_options() {
            let Some(name) = option.name() else {
                continue;
            };
            if name.text() == "publish_via_partition_root" {
                options.via_root = Some(attribute_bool(&option));
                continue;
            }
            if name.text() != "publish" {
                continue;
            }
            let Some(value) = option
                .attribute_value()
                .and_then(|value| value.literal())
                .and_then(|literal| literal.string_value())
            else {
                continue;
            };
            let mut publishes = PublishedActions {
                update: false,
                delete: false,
            };
            for action in value.split(',') {
                let action = action.trim();
                if publish_value_is(action, "update") {
                    publishes.update = true;
                } else if publish_value_is(action, "delete") {
                    publishes.delete = true;
                }
            }
            options.publishes = Some(publishes);
        }
        options
    }
}

fn publish_value_is(value: &str, name: &str) -> bool {
    match value
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
    {
        Some(quoted) => quoted == name,
        None => value.eq_ignore_ascii_case(name),
    }
}
