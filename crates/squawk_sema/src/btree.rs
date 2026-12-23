#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BtreeStrategy {
    Less,
    LessEqual,
    Equal,
    GreaterEqual,
    Greater,
}

impl BtreeStrategy {
    pub(crate) fn from_number(number: u16) -> Option<BtreeStrategy> {
        match number {
            1 => Some(BtreeStrategy::Less),
            2 => Some(BtreeStrategy::LessEqual),
            3 => Some(BtreeStrategy::Equal),
            4 => Some(BtreeStrategy::GreaterEqual),
            5 => Some(BtreeStrategy::Greater),
            _ => None,
        }
    }

    fn bit(self) -> u8 {
        match self {
            BtreeStrategy::Less => 1 << 1,
            BtreeStrategy::LessEqual => 1 << 2,
            BtreeStrategy::Equal => 1 << 3,
            BtreeStrategy::GreaterEqual => 1 << 4,
            BtreeStrategy::Greater => 1 << 5,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct BtreeStrategies(u8);

impl BtreeStrategies {
    const NOT_EQUAL: u8 = 1 << 6;

    pub(crate) fn none() -> BtreeStrategies {
        BtreeStrategies(0)
    }

    pub(crate) fn all() -> BtreeStrategies {
        BtreeStrategies(u8::MAX)
    }

    pub(crate) fn insert(&mut self, strategy: BtreeStrategy) {
        self.0 |= strategy.bit();
    }

    pub(crate) fn insert_not_equal(&mut self) {
        self.0 |= Self::NOT_EQUAL;
    }

    pub(crate) fn intersect(self, other: BtreeStrategies) -> BtreeStrategies {
        BtreeStrategies(self.0 & other.0)
    }

    pub(crate) fn is_empty(self) -> bool {
        self.0 == 0
    }
}
