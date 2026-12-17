use crate::*;

capabilities! { Flags: u32 { A = 1, #[cfg(any())] HIDDEN = 2, B = 4 } }
additions! { Extra: u32 { FALLBACK = 1 } }

struct Provider(Flags, Extra);
capability_provider!(Provider, Flags, |p| p.0);
addition_provider!(Provider, Extra, |p| p.1);

#[test]
fn metadata_and_providers() {
    let p = Provider(Flags::A, Extra::FALLBACK);
    assert!(p.supports(Flags::A));
    assert!(!p.supports(Flags::B));
    assert!(p.capabilities().contains(Flags::A));
    assert!(p.additions().contains(Extra::FALLBACK));
    assert!(p.require_additions(Extra::FALLBACK).is_ok());
    assert_eq!(Flags::FLAGS.len(), 2);
    assert_eq!(Flags::named("HIDDEN"), None);
    assert_eq!(Flags::named("B"), Some(Flags::B));
    assert_eq!(p.capabilities().enabled().next().unwrap().name, "A");
    assert_eq!(Flags::ALL.enabled().count(), 2);
    assert_eq!(Flags::from_bits(2), None);
    assert!(Flags::empty().is_empty());
    assert_eq!(Flags::ALL.bits(), 5);
    assert_eq!(Flags::ALL.count(), 2);
    assert!(Flags::ALL.intersects(Flags::A));
    assert_eq!(Extra::ALL.bits(), 1);
    assert_eq!(Extra::from_bits(2), None);
    assert!(Extra::empty().is_empty());
    assert_eq!(Extra::ALL.count(), 1);
    assert!(Extra::ALL.intersects(Extra::FALLBACK));
}
