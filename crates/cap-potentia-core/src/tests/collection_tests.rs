use crate::*;

capabilities! { pub Flags: u128 { A = 1, B = 1 << 127 } }

#[test]
fn assignment_and_collection() {
    let mut flags = Flags::empty();
    flags |= Flags::A;
    flags |= Flags::B;
    assert_eq!(flags, Flags::ALL);
    flags &= Flags::B;
    assert_eq!(flags, Flags::B);
    flags -= Flags::B;
    assert!(flags.is_empty());
    let collected: Flags = [Flags::A, Flags::B, Flags::A].into_iter().collect();
    assert_eq!(collected, Flags::ALL);
    assert_eq!(collected.bits(), 1 | (1 << 127));
    assert_eq!(collected.count(), 2);
    assert!(collected.intersects(Flags::B));
    assert!(collected.contains(Flags::A | Flags::B));
    assert_eq!(Flags::from_bits(2), None);
}
