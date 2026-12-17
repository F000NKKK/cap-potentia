use crate::*;

capabilities! {
    Flags: u32 {
        A = 1,
        B = 2,
        C = 4,
    }
}

#[test]
fn exhaustive_compound_requirements() {
    for all in 0..8 {
        for any in 0..8 {
            for available in 0..8 {
                let result = Requirements::all(Flags::from_bits(all).unwrap())
                    .with_any(Flags::from_bits(any).unwrap())
                    .evaluate(Flags::from_bits(available).unwrap());
                let missing = all & !available;
                let observed = Flags::from_bits(available).unwrap();
                let mandatory = Flags::from_bits(all).unwrap();
                let alternatives = Flags::from_bits(any).unwrap();
                assert_eq!(observed.contains(mandatory), missing == 0);
                assert_eq!(observed.intersects(alternatives), available & any != 0);
                assert_eq!(observed.count(), available.count_ones());
                assert_eq!(observed.is_empty(), available == 0);
                let alternatives = if any & available == 0 { any } else { 0 };
                match result {
                    Ok(()) => assert_eq!(missing | alternatives, 0),
                    Err(error) => {
                        assert_ne!(missing | alternatives, 0);
                        assert_eq!(error.missing_all.bits(), missing);
                        assert_eq!(error.unsatisfied_any.bits(), alternatives);
                        assert_eq!(error.available.bits(), available);
                    }
                }
            }
        }
    }
    assert_eq!(Flags::ALL.bits(), 7);
    assert_eq!(Flags::A.union(Flags::B).union(Flags::C), Flags::ALL);
}
