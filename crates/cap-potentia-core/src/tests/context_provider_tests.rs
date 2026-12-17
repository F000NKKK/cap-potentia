use crate::*;

use core::cell::Cell;

capabilities! { pub Flags: u8 { READ = 1, WRITE = 2 } }

struct Provider(Cell<u32>);
impl AvailabilityProvider for Provider {
    type Set = Flags;
    type Target = str;
    type Error = u8;

    fn availability(&self, target: &str) -> Result<Availability<Flags>, u8> {
        self.0.set(self.0.get() + 1);
        if target == "unknown" {
            return Err(7);
        }
        Ok(Availability::new(Flags::ALL, Flags::ALL, Flags::READ).unwrap())
    }
}

#[test]
fn observation_failure_is_not_denial() {
    let p = Provider(Cell::new(0));
    assert_eq!(require_for(&p, "known", Flags::READ), Ok(()));
    assert_eq!(
        require_for(&p, "unknown", Flags::READ),
        Err(ContextError::Observation(7))
    );
    match require_for(&p, "known", Flags::WRITE) {
        Err(ContextError::Requirement(error)) => assert_eq!(error.unauthorized, Flags::WRITE),
        other => panic!("unexpected result: {other:?}"),
    }
    assert_eq!(p.0.get(), 3);
    let known = p.availability("known").unwrap();
    let executable = known.executable();
    assert!(!executable.is_empty());
    assert!(!executable.intersects(Flags::WRITE));
    assert_eq!(executable.count(), 1);
    assert_eq!(Flags::from_bits(executable.bits()), Some(Flags::READ));
}

#[derive(Debug)]
struct ObservationFailure;

impl core::fmt::Display for ObservationFailure {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("observation failed")
    }
}

impl core::error::Error for ObservationFailure {}

#[test]
fn contextual_error_preserves_source() {
    use core::error::Error;

    let observation = ContextError::<Flags, _>::Observation(ObservationFailure);
    assert!(observation.source().unwrap().is::<ObservationFailure>());

    let unavailable = Availability::new(Flags::ALL, Flags::ALL, Flags::READ)
        .unwrap()
        .require(Flags::WRITE)
        .unwrap_err();
    let requirement = ContextError::<Flags, ObservationFailure>::Requirement(unavailable);
    let source = requirement.source().unwrap();
    assert_eq!(
        source.downcast_ref::<Unavailable<Flags>>(),
        Some(&unavailable)
    );
}
