# cap-potentia

Version 0.1.0. Public facade for the portable capability engine.

## Quick start

A component can support an operation even when it cannot execute it in the
current context. Opt-in additions live in their own set and never satisfy a
native requirement.

```rust
use cap_potentia::prelude::*;

capabilities! { Native: u8 { READ = 1, WRITE = 2 } }
additions! { Optional: u8 { CACHED_READ = 1 } }

struct Reader {
    enable_cache: bool,
}

capability_provider!(Reader, Native, |_reader| Native::READ);
addition_provider!(Reader, Optional, |reader| {
    if reader.enable_cache { Optional::CACHED_READ } else { Optional::empty() }
});

let reader = Reader { enable_cache: true };
let snapshot = Snapshot::capture(&reader);
let requirement = capability_expr!(and(all(Native::READ), not(any(Native::WRITE))));
assert!(requirement.matches(snapshot.native));
assert!(snapshot.additions.contains(Optional::CACHED_READ));
assert!(!snapshot.native.contains(Native::WRITE));

let available = Availability::new(snapshot.native, Native::READ, Native::empty()).unwrap();
let unavailable = available.require(Native::READ).unwrap_err();
assert_eq!(unavailable.unauthorized, Native::READ);
assert_eq!(unavailable.unsupported, Native::empty());
```

System adapters, permission checks and fallback activation belong to the
application or backend, not this crate.
See the [workspace documentation](https://github.com/F000NKKK/cap-potentia).
