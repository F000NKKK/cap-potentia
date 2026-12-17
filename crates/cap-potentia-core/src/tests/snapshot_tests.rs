use crate::*;

use core::cell::Cell;

capabilities! { pub Native: u8 { READ = 1, WRITE = 2 } }
additions! { pub Extra: u8 { EVENTUAL = 1 } }

struct Provider(Cell<u32>, Cell<u32>);
capability_provider!(Provider, Native, |p| {
    p.0.set(p.0.get() + 1);
    Native::READ
});
addition_provider!(Provider, Extra, |p| {
    p.1.set(p.1.get() + 1);
    Extra::EVENTUAL
});

#[test]
fn snapshot_preserves_independent_tiers() {
    let p = Provider(Cell::new(0), Cell::new(0));
    let first = Snapshot::capture(&p);
    assert_eq!((p.0.get(), p.1.get()), (1, 1));
    let second = Snapshot {
        native: Native::WRITE,
        additions: Extra::empty(),
    };
    assert_eq!(first.union(second).native, Native::ALL);
    assert_eq!(first.union(second).additions, Extra::EVENTUAL);
    assert_eq!(first.intersection(second).native, Native::empty());
    assert_eq!(first.intersection(second).additions, Extra::empty());
    assert!(first.native.contains(Native::READ));
    assert!(!first.native.intersects(Native::WRITE));
    assert_eq!(first.native.count(), 1);
    assert!(first.intersection(second).native.is_empty());
    assert_eq!(Native::from_bits(first.native.bits()), Some(first.native));
    assert!(first.additions.contains(Extra::EVENTUAL));
    assert!(first.additions.intersects(Extra::EVENTUAL));
    assert_eq!(first.additions.count(), 1);
    assert!(first.intersection(second).additions.is_empty());
    assert_eq!(
        Extra::from_bits(first.additions.bits()),
        Some(first.additions)
    );
}
