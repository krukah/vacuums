use super::super::ladder::*;

#[test]
fn test_ladder_not() {
    assert_eq!(!Ladder::Lower, Ladder::Raise);
    assert_eq!(!Ladder::Raise, Ladder::Lower);
}
