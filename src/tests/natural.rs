use super::super::natural::*;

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
