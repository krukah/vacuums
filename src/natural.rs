#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
/// wrapper type around integers
pub struct Natural(usize);

impl std::ops::Add for Natural {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0)
    }
}
impl From<usize> for Natural {
    fn from(value: usize) -> Self {
        Self(value)
    }
}
impl std::fmt::Display for Natural {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
impl Natural {
    #[must_use]
    pub fn zero() -> Self {
        Self(0)
    }
    #[must_use]
    pub fn unit() -> Self {
        Self(1)
    }
    #[must_use]
    pub fn size(&self) -> usize {
        self.0
    }
    /// approximate the count as a float, for drawing
    #[must_use]
    pub fn to_f32(self) -> f32 {
        self.0 as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_natural_zero() {
        assert_eq!(Natural::zero().size(), 0);
    }
    #[test]
    fn test_natural_unit() {
        assert_eq!(Natural::unit().size(), 1);
    }
    #[test]
    fn test_natural_add() {
        assert_eq!(Natural::unit() + Natural::unit(), Natural::from(2));
        assert_eq!(Natural::zero() + Natural::zero(), Natural::zero());
        assert_eq!(Natural::zero() + Natural::unit(), Natural::unit());
    }
}
