use rustc_hash::FxHashMap;
use squawk_syntax::ast;

use crate::ir::CteId;
use crate::query_scopes::{QueryContextLevel, QueryDepth};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct CteMark(usize);

pub(crate) struct DetachedCtes {
    mark: CteMark,
    ctes: Vec<CteId>,
}

pub(crate) struct PendingCte {
    pub(crate) id: CteId,
    pub(crate) with_table: ast::WithTable,
    pub(crate) depth: QueryDepth,
    pub(crate) ctes: CteMark,
}

#[derive(Clone, Copy)]
struct CteLevel {
    depth: QueryDepth,
    query_contexts: QueryContextLevel,
}

#[derive(Default)]
pub(crate) struct CteScopes {
    stack: Vec<CteId>,
    pending: Vec<PendingCte>,
    levels: FxHashMap<CteId, CteLevel>,
}

impl CteScopes {
    pub(crate) fn mark(&self) -> CteMark {
        CteMark(self.stack.len())
    }

    pub(crate) fn push(&mut self, id: CteId) {
        self.stack.push(id);
    }

    pub(crate) fn pop(&mut self) {
        self.stack.pop();
    }

    pub(crate) fn truncate(&mut self, mark: CteMark) {
        self.stack.truncate(mark.0);
    }

    pub(crate) fn iter(&self) -> std::slice::Iter<'_, CteId> {
        self.stack.iter()
    }

    pub(crate) fn detach(&mut self, mark: CteMark) -> DetachedCtes {
        DetachedCtes {
            mark,
            ctes: self.stack.split_off(mark.0),
        }
    }

    pub(crate) fn reattach(&mut self, detached: DetachedCtes) {
        debug_assert!(self.mark() == detached.mark);
        self.stack.extend(detached.ctes);
    }

    pub(crate) fn push_pending(&mut self, pending: PendingCte) {
        self.pending.push(pending);
    }

    pub(crate) fn take_pending(&mut self, id: CteId) -> Option<PendingCte> {
        let index = self.pending.iter().position(|pending| pending.id == id)?;
        Some(self.pending.remove(index))
    }

    pub(crate) fn set_level(
        &mut self,
        id: CteId,
        depth: QueryDepth,
        query_contexts: QueryContextLevel,
    ) {
        self.levels.insert(
            id,
            CteLevel {
                depth,
                query_contexts,
            },
        );
    }

    pub(crate) fn hoist_levels(&mut self, mark: CteMark) {
        for cte in &self.stack[mark.0..] {
            if let Some(level) = self.levels.get_mut(cte) {
                level.depth = level.depth.parent();
            }
        }
    }

    pub(crate) fn is_nested(
        &self,
        cte: CteId,
        depth: QueryDepth,
        query_contexts: QueryContextLevel,
    ) -> bool {
        self.levels
            .get(&cte)
            .is_some_and(|level| depth > level.depth || query_contexts > level.query_contexts)
    }
}
