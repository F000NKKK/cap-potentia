<div align="center">

<a id="top"></a>

# Cap Potentia

### Universal Capability Engine for Rust

[![Crates.io](https://img.shields.io/crates/v/cap-potentia.svg)](https://crates.io/crates/cap-potentia)
[![docs.rs](https://docs.rs/cap-potentia/badge.svg)](https://docs.rs/cap-potentia)
[![Downloads](https://img.shields.io/crates/d/cap-potentia.svg)](https://crates.io/crates/cap-potentia)
[![CI](https://github.com/F000NKKK/cap-potentia/actions/workflows/ci.yml/badge.svg)](https://github.com/F000NKKK/cap-potentia/actions/workflows/ci.yml)
[![License: MPL 2.0](https://img.shields.io/badge/license-MPL--2.0-blue.svg)](LICENSE)
[![MSRV](https://img.shields.io/badge/MSRV-1.100-lightgrey.svg)](Cargo.toml)
[![Rust](https://img.shields.io/badge/Rust-2024-orange.svg)](Cargo.toml)

![Linux](https://img.shields.io/badge/Linux-CI-blue)
![Windows](https://img.shields.io/badge/Windows-CI-blue)
![macOS](https://img.shields.io/badge/macOS-CI-blue)

🇺🇸 **English** | 🇷🇺 [Русский](README.ru.md)

[crates.io](https://crates.io/crates/cap-potentia) • [API docs](https://docs.rs/cap-potentia) • [Architecture](ARCHITECTURE.md) • [Changelog](CHANGELOG.md) • [Source](crates/) • [Release tooling](scripts/release.py)

</div>

---

## Overview

Cap Potentia is a foundational library for describing and checking capabilities independently of operating system and application domain.

> Released: 0.1.0.

- Declare typed native capabilities and opt-in additions with separate macros.
- Evaluate mandatory flags, alternatives and nested Boolean expressions against a captured set.
- Keep support, readiness and authorization independent. A capability check never grants permission or executes the operation.
- Use the engine in `no_std` without external dependencies or heap allocation.

See the [tested quick start](crates/cap-potentia/README.md).

## Expression evaluation

Choose the evaluation strategy according to the workload:

| API | Use |
| --- | --- |
| `Requirements` | Mandatory flags and alternatives |
| `capability_matches!` | Direct, short-circuit evaluation of static predicates |
| `Expression` / `capability_expr!` | Borrowed runtime expression trees |
| `PreparedExpression` | Repeated checks over up to six independent flags |

Preparation evaluates up to 64 subsets and stores their results in a single
`u64`. Lookup returns `None` for snapshots outside the selected domain or
partial flag groups. It does not silently treat an unsupported snapshot as a
negative predicate result. Preparation is not necessarily faster for one-off
checks; measure both construction and lookup costs.

## Workspace architecture

| Crate | Responsibility |
| --- | --- |
| [cap-potentia-core](crates/cap-potentia-core/README.md) | Portable core |
| [cap-potentia](crates/cap-potentia/README.md) | Public facade |

The core is OS-independent. Linux, Windows and macOS are CI targets; system operations belong to consuming libraries.

## Installation

Install from crates.io (Rust 1.100.0+, edition 2024).

```toml
[dependencies]
cap-potentia = "0.1.0"
```

## Quick Start

```rust
use cap_potentia::prelude::*;

capabilities! { Native: u8 { READ = 1, WRITE = 2 } }

struct Reader;
capability_provider!(Reader, Native, |_reader| Native::READ);

let available = Reader.capabilities();
assert!(Reader.supports(Native::READ));
assert!(capability_matches!(available; and(all(Native::READ), not(any(Native::WRITE)))));

let expression = capability_expr!(all(Native::READ));
let prepared = PreparedExpression::new(&expression, [Native::READ, Native::WRITE]).unwrap();
assert_eq!(prepared.matches(available), Some(true));
```

Extended example with additions, Snapshot and Availability: [cap-potentia](crates/cap-potentia/README.md).

## Documentation

| Crate | crates.io | docs.rs |
| --- | --- | --- |
| cap-potentia | [Registry](https://crates.io/crates/cap-potentia) | [API](https://docs.rs/cap-potentia) |
| cap-potentia-core | [Registry](https://crates.io/crates/cap-potentia-core) | [API](https://docs.rs/cap-potentia-core) |

## Performance

On Linux x86-64 (AMD EPYC 9V74, Rust 1.100.0), enabled flag enumeration is 4.33x faster than bitflags 2.13.2 in the reported workload. Basic operations are comparable. [All ten scenarios, measured revision and comparison limitations](benchmarks/comparison/README.md#reported-linux-baseline).

## Development

```sh
python3 scripts/check_architecture.py --self-test
python3 scripts/check_architecture.py
python3 -B scripts/test_release.py
cargo fmt --all --check
cargo test --workspace --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

## Workspace releases

Python 3.11+ and Rust 1.100+. Preview the next minor release and check both packages without uploading anything:

```sh
python3 scripts/release.py --bump minor --publish --dry-run
cargo package --workspace
```

The preview makes no changes. For later versions, put release notes under
`Unreleased` and use `--bump patch|minor|major --dry-run` to preview a bump.
Actual publication needs a clean `master` checkout at `origin/master` and
Cargo/GitHub credentials. The release script verifies and publishes the core
before the facade, then creates the tag and GitHub release.

## License

[MPL-2.0](LICENSE).
