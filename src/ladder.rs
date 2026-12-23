#[derive(Clone, Debug, Copy, PartialEq, Eq)]
/// represents a single ladder operator
pub enum Ladder {
    Lower,
    Raise,
}

impl From<u64> for Ladder {
    fn from(x: u64) -> Self {
        match x.count_ones() {
            0 => Self::Raise,
            1 => Self::Lower,
            _ => panic!("invalid ladder value: {x}"),
        }
    }
}

impl std::ops::Not for Ladder {
    type Output = Self;

    fn not(self) -> Self::Output {
        match self {
            Self::Lower => Self::Raise,
            Self::Raise => Self::Lower,
        }
    }
}
