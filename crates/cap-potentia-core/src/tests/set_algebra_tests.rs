use crate::*;

capabilities! {
    Test: u32 {
        READ = 1,
        WRITE = 2,
        WATCH = 4,
    }
}

#[test]
fn exhaustive_set_operations() {
    for a in 0..8 {
        for b in 0..8 {
            let left = Test::from_bits(a).unwrap();
            let right = Test::from_bits(b).unwrap();
            assert_eq!(left.union(right).bits(), a | b);
            assert_eq!(left.intersection(right).bits(), a & b);
            assert_eq!(left.difference(right).bits(), a & !b);
            assert_eq!(left.contains(right), a & b == b);
            assert_eq!(left.intersects(right), a & b != 0);
            assert_eq!(left.is_empty(), a == 0);
            assert_eq!(left.count(), a.count_ones());
            match left.require(right) {
                Ok(()) => assert_eq!(a & b, b),
                Err(error) => {
                    assert_eq!(error.requested(), right);
                    assert_eq!(error.available(), left);
                    assert_eq!(error.missing().bits(), b & !a);
                }
            }
        }
    }
    assert_eq!(Test::empty().bits(), 0);
    assert_eq!(Test::ALL.bits(), 7);
    assert_eq!(Test::from_bits(8), None);
    assert_eq!(Test::READ.bits(), 1);
    assert_eq!(Test::WRITE.bits(), 2);
    assert_eq!(Test::WATCH.bits(), 4);
}
