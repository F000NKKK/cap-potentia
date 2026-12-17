# Architecture

`cap-potentia` → `cap-potentia-core`.

Both crates are no_std, forbid unsafe code and have no external dependencies. Domain-specific capabilities belong to their owning packages. Native support and opt-in additions must remain distinct. OS-specific probing belongs to consuming backends; portable contracts do not require OS backends. Linux, Windows and Darwin are CI targets. No legacy compatibility layer.
