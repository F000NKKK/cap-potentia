use crate::*;

capabilities! { Flags: u64 { A = 1, B = 2, C = 4 } }
const AB: Flags = capability_set!(Flags; A, B);

#[test]
fn const_sets_and_operators() {
    assert_eq!(AB, Flags::A | Flags::B);
    assert_eq!(AB & Flags::B, Flags::B);
    assert_eq!(AB - Flags::A, Flags::B);
    assert_eq!(!AB, Flags::C);
    assert_eq!(AB.count(), 2);
    assert!(AB.intersects(Flags::A));
    assert!(AB.contains(Flags::B));
    assert!(capability_set!(Flags;).is_empty());
    assert_eq!(Flags::from_bits(AB.bits()), Some(AB));
    assert!(
        requirements!(Flags; all: [A], any: [B, C])
            .evaluate(AB)
            .is_ok()
    );
}
