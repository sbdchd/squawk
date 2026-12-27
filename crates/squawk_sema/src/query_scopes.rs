use smallvec::SmallVec;

use crate::expr_context::ExprContext;
use crate::interner::Name;
use crate::ir::{ColumnId, QueryId, ScopeId, SourcePosition, SourceRange, WindowId};

#[derive(Clone, Copy)]
struct QueryContext {
    depth: QueryDepth,
    context: ExprContext,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct QueryContextLevel(usize);

#[derive(Default)]
pub(crate) struct QueryContexts {
    stack: Vec<QueryContext>,
}

impl QueryContexts {
    pub(crate) fn level(&self) -> QueryContextLevel {
        QueryContextLevel(self.stack.len())
    }

    pub(crate) fn push(&mut self, depth: QueryDepth, context: ExprContext) {
        self.stack.push(QueryContext { depth, context });
    }

    pub(crate) fn pop(&mut self) {
        self.stack.pop();
    }

    pub(crate) fn context_at(&self, depth: QueryDepth) -> Option<ExprContext> {
        self.stack
            .iter()
            .find(|query| query.depth == depth)
            .map(|query| query.context)
    }
}

pub(crate) struct ScopeMerge {
    pub(crate) name: Name,
    pub(crate) column: ColumnId,
    pub(crate) sources: SourceRange,
}

pub(crate) struct QueryScope {
    depth: QueryDepth,
    pub(crate) query: QueryId,
    pub(crate) scope: ScopeId,
    pub(crate) merges: Vec<ScopeMerge>,
    windows: SmallVec<[WindowId; 2]>,
    pub(crate) alias_boundary: SourcePosition,
    pub(crate) nullable: Vec<SourceRange>,
}

impl QueryScope {
    pub(crate) fn depth(&self) -> QueryDepth {
        self.depth
    }

    pub(crate) fn windows(&self) -> &[WindowId] {
        &self.windows
    }

    pub(crate) fn push_window(&mut self, window: WindowId) {
        self.windows.push(window);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct QueryDepth(usize);

impl QueryDepth {
    pub(crate) fn parent(self) -> QueryDepth {
        QueryDepth(self.0 - 1)
    }

    pub(crate) fn child(self) -> QueryDepth {
        QueryDepth(self.0 + 1)
    }
}

pub(crate) struct DetachedScopes {
    depth: QueryDepth,
    scopes: Vec<QueryScope>,
}

#[derive(Default)]
pub(crate) struct QueryScopes {
    stack: Vec<QueryScope>,
}

impl QueryScopes {
    pub(crate) fn depth(&self) -> QueryDepth {
        QueryDepth(self.stack.len())
    }

    pub(crate) fn current(&self) -> Option<&QueryScope> {
        self.stack.last()
    }

    pub(crate) fn current_mut(&mut self) -> Option<&mut QueryScope> {
        self.stack.last_mut()
    }

    pub(crate) fn at(&self, depth: QueryDepth) -> &QueryScope {
        &self.stack[depth.0 - 1]
    }

    pub(crate) fn iter(&self) -> std::slice::Iter<'_, QueryScope> {
        self.stack.iter()
    }

    pub(crate) fn push(&mut self, query: QueryId, scope: ScopeId) {
        self.stack.push(QueryScope {
            depth: self.depth().child(),
            query,
            scope,
            merges: vec![],
            windows: SmallVec::new(),
            alias_boundary: SourcePosition::new(0),
            nullable: vec![],
        });
    }

    pub(crate) fn pop(&mut self) {
        self.stack.pop();
    }

    pub(crate) fn detach(&mut self, depth: QueryDepth) -> DetachedScopes {
        DetachedScopes {
            depth,
            scopes: self.stack.split_off(depth.0),
        }
    }

    pub(crate) fn reattach(&mut self, detached: DetachedScopes) {
        debug_assert!(self.depth() == detached.depth);
        self.stack.extend(detached.scopes);
    }

    pub(crate) fn find(&self, f: impl Fn(&QueryScope) -> bool) -> Option<&QueryScope> {
        self.stack.iter().rev().find(|scope| f(scope))
    }

    pub(crate) fn find_ancestor(&self, f: impl Fn(&QueryScope) -> bool) -> Option<&QueryScope> {
        self.stack.iter().rev().skip(1).find(|scope| f(scope))
    }
}
