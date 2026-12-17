use crate::*;

additions! {
    Extra: u32 {
        EVENTUAL_MONITORING = 1,
    }
}

struct Provider;

impl AdditionProvider for Provider {
    type Set = Extra;
}

#[test]
fn additions_are_not_available_by_default() {
    assert_eq!(Provider.additions(), Extra::empty());
    assert!(Provider.additions().is_empty());
    assert!(!Provider.additions().intersects(Extra::EVENTUAL_MONITORING));
    assert!(Extra::ALL.contains(Extra::EVENTUAL_MONITORING));
    assert_eq!(Extra::ALL.count(), 1);
    assert_eq!(
        Provider
            .require_additions(Extra::EVENTUAL_MONITORING)
            .unwrap_err()
            .missing(),
        Extra::EVENTUAL_MONITORING
    );
    assert_eq!(Extra::ALL.bits(), 1);
    assert_eq!(Extra::from_bits(2), None);
}
