use super::super::expression::*;
use crate::natural::Natural;

#[test]
fn test_2_char_expressions() {
    assert_eq!(Expression::from("01").expectation(), Natural::unit()); // non-zero
    assert_eq!(Expression::from("10").expectation(), Natural::zero());
    assert_eq!(Expression::from("00").expectation(), Natural::zero());
    assert_eq!(Expression::from("11").expectation(), Natural::zero());
}

#[test]
fn test_3_char_expressions() {
    assert_eq!(Expression::from("000").expectation(), Natural::zero());
    assert_eq!(Expression::from("001").expectation(), Natural::zero());
    assert_eq!(Expression::from("010").expectation(), Natural::zero());
    assert_eq!(Expression::from("011").expectation(), Natural::zero());
    assert_eq!(Expression::from("100").expectation(), Natural::zero());
    assert_eq!(Expression::from("101").expectation(), Natural::zero());
    assert_eq!(Expression::from("110").expectation(), Natural::zero());
    assert_eq!(Expression::from("111").expectation(), Natural::zero());
}

#[test]
fn test_iteration() {
    let mut iter = Expression::all();
    assert_eq!(iter.next().unwrap(), Expression::from(""));
    assert_eq!(iter.next().unwrap(), Expression::from("00"));
    assert_eq!(iter.next().unwrap(), Expression::from("01"));
    assert_eq!(iter.next().unwrap(), Expression::from("10"));
    assert_eq!(iter.next().unwrap(), Expression::from("11"));
    assert_eq!(iter.next().unwrap(), Expression::from("0000"));
    assert_eq!(iter.next().unwrap(), Expression::from("0001"));
    assert_eq!(iter.next().unwrap(), Expression::from("0010"));
    assert_eq!(iter.next().unwrap(), Expression::from("0011"));
    assert_eq!(iter.next().unwrap(), Expression::from("0100"));
    assert_eq!(iter.next().unwrap(), Expression::from("0101"));
    assert_eq!(iter.next().unwrap(), Expression::from("0110"));
    assert_eq!(iter.next().unwrap(), Expression::from("0111"));
    assert_eq!(iter.next().unwrap(), Expression::from("1000"));
    assert_eq!(iter.next().unwrap(), Expression::from("1001"));
    assert_eq!(iter.next().unwrap(), Expression::from("1010"));
    assert_eq!(iter.next().unwrap(), Expression::from("1011"));
    assert_eq!(iter.next().unwrap(), Expression::from("1100"));
    assert_eq!(iter.next().unwrap(), Expression::from("1101"));
    assert_eq!(iter.next().unwrap(), Expression::from("1110"));
    assert_eq!(iter.next().unwrap(), Expression::from("1111"));
}

#[test]
fn test_runaway_substitution_1() {
    let expression = Expression::from("00011110100001111100101101101111");
    let expectation = Natural::zero();
    assert_eq!(expression.expectation(), expectation);
}

#[test]
fn test_runaway_substitution_2() {
    let expression = Expression::from("0000000001101110111001111110010101110111100010000011010011111111");
    let expectation = Natural::zero();
    assert_eq!(expression.expectation(), expectation);
}

#[test]
fn test_8_char_expressions() {
    let expression = Expression::from("00100111");
    let expectation = Natural::from(12);
    assert_eq!(expression.expectation(), expectation);
    let expression = Expression::from("01001101");
    let expectation = Natural::from(2);
    assert_eq!(expression.expectation(), expectation);
}

#[test]
fn test_from_str() {
    let expr = Expression::from("101");
    assert_eq!(expr.size(), 3);
    assert_eq!(expr.bits(), 0b101);
}

#[test]
fn test_concatenation() {
    let a = Expression::from("010");
    let b = Expression::from("100");
    let c = Expression::from("010100");
    assert_eq!(a * b, c);
}

#[test]
fn test_split() {
    let (left, unit, rght) = Expression::from("110100").split();
    assert_eq!(left, Expression::from("11"));
    assert_eq!(unit, Expression::from("10"));
    assert_eq!(rght, Expression::from("00"));
}
