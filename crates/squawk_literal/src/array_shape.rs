use text_size::TextRange;

use crate::input_error::{InputError, InputErrorKind};

pub(crate) const MAX_DIMENSIONS: usize = 6;

pub(crate) struct Shape {
    pub(crate) checking: bool,
    specified: bool,
    ndim: usize,
    nest: usize,
    frozen: bool,
    dims: [i64; MAX_DIMENSIONS],
    nelems: [i64; MAX_DIMENSIONS],
}

impl Shape {
    pub(crate) fn new(checking: bool, sizes: &[i64]) -> Shape {
        let mut dims = [-1; MAX_DIMENSIONS];
        dims[..sizes.len()].copy_from_slice(sizes);
        let specified = !sizes.is_empty();
        Shape {
            checking,
            specified,
            ndim: sizes.len(),
            nest: 0,
            frozen: specified,
            dims,
            nelems: [0; MAX_DIMENSIONS],
        }
    }

    pub(crate) fn level_start(&mut self, range: TextRange) -> Option<InputError> {
        if !self.checking {
            return None;
        }
        if self.nest >= MAX_DIMENSIONS {
            self.checking = false;
            return Some(InputError {
                kind: InputErrorKind::ArrayTooManyDimensions,
                range: Some(range),
            });
        }
        self.nelems[self.nest] = 0;
        self.nest += 1;
        if self.nest > self.ndim {
            if self.frozen {
                return Some(self.mismatch(range));
            }
            self.ndim = self.nest;
        }
        None
    }

    pub(crate) fn level_end(&mut self, range: TextRange) -> Option<InputError> {
        if !self.checking {
            return None;
        }
        self.nest -= 1;
        if self.nest > 0 {
            self.nelems[self.nest - 1] += 1;
        }
        if self.dims[self.nest] < 0 {
            self.dims[self.nest] = self.nelems[self.nest];
        } else if self.nelems[self.nest] != self.dims[self.nest] {
            return Some(self.mismatch(range));
        }
        None
    }

    pub(crate) fn element(&mut self, range: TextRange) -> Option<InputError> {
        if !self.checking {
            return None;
        }
        self.frozen = true;
        if self.nest != self.ndim {
            return Some(self.mismatch(range));
        }
        self.nelems[self.nest - 1] += 1;
        None
    }

    fn mismatch(&mut self, range: TextRange) -> InputError {
        self.checking = false;
        InputError {
            kind: if self.specified {
                InputErrorKind::ArrayDimensionsMismatch
            } else {
                InputErrorKind::ArraySubArraysMismatch
            },
            range: Some(range),
        }
    }
}
