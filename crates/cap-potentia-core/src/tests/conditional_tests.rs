use crate::*;

capabilities! {
    Flags: u32 {
        /// Always present.
        A = 1,
        #[cfg(any())]
        DISABLED = 2,
        #[cfg(all())]
        /// Enabled at compile time.
        B = 4,
    }
}

#[test]
fn disabled_flags_are_not_in_the_mask() {
    assert_eq!(Flags::ALL.bits(), 5);
    assert_eq!(Flags::from_bits(2), None);
    assert_eq!(Flags::A.union(Flags::B), Flags::ALL);
    assert!(Flags::ALL.contains(Flags::A));
    assert!(Flags::ALL.intersects(Flags::B));
    assert_eq!(Flags::ALL.intersection(Flags::A), Flags::A);
    assert_eq!(Flags::ALL.count(), 2);
    assert!(Flags::empty().is_empty());
}
