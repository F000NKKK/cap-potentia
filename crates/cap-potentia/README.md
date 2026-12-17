<div align="center">

# cap-potentia

### Universal Capability Engine for Rust

[![Crates.io](https://img.shields.io/crates/v/cap-potentia.svg)](https://crates.io/crates/cap-potentia)
[![docs.rs](https://docs.rs/cap-potentia/badge.svg)](https://docs.rs/cap-potentia)
[![Downloads](https://img.shields.io/crates/d/cap-potentia.svg)](https://crates.io/crates/cap-potentia)
[![CI](https://github.com/F000NKKK/cap-potentia/actions/workflows/ci.yml/badge.svg)](https://github.com/F000NKKK/cap-potentia/actions/workflows/ci.yml)
[![License: MPL 2.0](https://img.shields.io/badge/license-MPL--2.0-blue.svg)](https://github.com/F000NKKK/cap-potentia/blob/master/LICENSE)
[![MSRV](https://img.shields.io/badge/MSRV-1.100-lightgrey.svg)](https://github.com/F000NKKK/cap-potentia/blob/master/Cargo.toml)

[![Rust](https://img.shields.io/badge/Rust-2024-orange.svg)](https://github.com/F000NKKK/cap-potentia/blob/master/Cargo.toml)

![Linux](https://img.shields.io/badge/Linux-CI-blue)
![Windows](https://img.shields.io/badge/Windows-CI-blue)
![macOS](https://img.shields.io/badge/macOS-CI-blue)

[Overview](#overview) • [Features](#key-features) • [Installation](#installation) • [Quick Start](#quick-start) • [Documentation](#documentation)

</div>

---

## Overview

Application-facing facade re-exporting the complete portable core API.
The engine is OS-independent, with Linux, Windows and macOS CI targets.
It performs no system probes or permission changes.

## Key Features

- Separate typed native capabilities and opt-in additions.
- Mandatory and alternative requirements, static predicates and borrowed expression trees.
- Prepared truth tables for repeated checks over up to six independent flags.
- Independent support, readiness and authorization.
- No heap allocation, unsafe code or OS-specific dependencies; compatible with `no_std`.

## Installation

Version 0.1.0 requires Rust 1.100.0 or newer (edition 2024).
Install from crates.io:

```toml
[dependencies]
cap-potentia = "0.1.0"
```

No Cargo feature flags are required.

## Quick Start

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

## Contract Notes

Native capabilities and additions are separate domains. Additions never
implicitly satisfy native requirements. A successful check does not execute
an operation or grant permission. Snapshot capture is not atomic across
providers. Observation errors differ from unmet requirements.

Use `capability_matches!` for static predicates, `Expression` for borrowed
runtime trees, and `PreparedExpression` for repeated checks within a selected
domain. Prepared lookup returns `None` for snapshots outside that domain
or partial flag groups. Preparation evaluates up to 64 subsets; its cost
must be considered separately from lookup.

## Documentation

- [Published API reference](https://docs.rs/cap-potentia)
- [Registry package](https://crates.io/crates/cap-potentia)

- [Benchmark methodology and reported baseline](https://github.com/F000NKKK/cap-potentia/tree/master/benchmarks/comparison)

- [Workspace overview](https://github.com/F000NKKK/cap-potentia)
- [Architecture](https://github.com/F000NKKK/cap-potentia/blob/master/ARCHITECTURE.md)
- [Changelog](https://github.com/F000NKKK/cap-potentia/blob/master/CHANGELOG.md)
- [API source](https://github.com/F000NKKK/cap-potentia/tree/master/crates/cap-potentia/src)

Generate the local API reference with `cargo doc -p cap-potentia --no-deps`.

## License

Licensed under the [Mozilla Public License 2.0](https://github.com/F000NKKK/cap-potentia/blob/master/LICENSE).
