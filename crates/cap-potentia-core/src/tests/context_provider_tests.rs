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
