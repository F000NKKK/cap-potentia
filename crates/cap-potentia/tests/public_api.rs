use cap_potentia::prelude::*;

capabilities! {
    pub Native: u8 {
        READ = 1,
        WRITE = 2,
    }
}

additions! {
    pub Optional: u8 {
        CACHED_READ = 1,
    }
}

struct Reader;

capability_provider!(Reader, Native, |_reader| Native::READ);
addition_provider!(Reader, Optional, |_reader| Optional::CACHED_READ);

#[test]
fn facade_macros_and_contracts_compose() {
    let snapshot = Snapshot::capture(&Reader);
    let requested = capability_set!(Native; READ);
    let requirement = requirements!(Native; all: [READ], any: [READ, WRITE]);
    assert!(requirement.evaluate(snapshot.native).is_ok());
    let expression = capability_expr!(and(all(requested), not(any(Native::WRITE))));
    assert!(expression.matches(snapshot.native));
    assert_eq!(snapshot.additions, Optional::CACHED_READ);
    assert_eq!(Native::named("READ"), Some(requested));
    assert!(Reader.require(Native::WRITE).is_err());
    let availability = Availability::new(snapshot.native, requested, Native::empty()).unwrap();
    assert_eq!(
        availability.require(requested).unwrap_err().unauthorized,
        requested
    );
}
