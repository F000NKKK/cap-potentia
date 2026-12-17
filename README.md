<div align="center">

<a id="top"></a>

# Cap Potentia

### Universal Capability Engine for Rust

[![CI](https://github.com/F000NKKK/cap-potentia/actions/workflows/ci.yml/badge.svg)](https://github.com/F000NKKK/cap-potentia/actions/workflows/ci.yml)
[![License: MPL 2.0](https://img.shields.io/badge/license-MPL--2.0-blue.svg)](LICENSE)
[![MSRV](https://img.shields.io/badge/MSRV-1.100-lightgrey.svg)](Cargo.toml)
[![Rust](https://img.shields.io/badge/Rust-2024-orange.svg)](Cargo.toml)

![Linux](https://img.shields.io/badge/Linux-CI-blue)
![Windows](https://img.shields.io/badge/Windows-CI-blue)
![macOS](https://img.shields.io/badge/macOS-CI-blue)

🇺🇸 **English** | 🇷🇺 [Русский](README.ru.md)

[Architecture](ARCHITECTURE.md) • [Changelog](CHANGELOG.md) • [Source](crates/) • [Release tooling](scripts/release.py)

</div>

---

## Overview

Cap Potentia is a foundational library for describing and checking capabilities independently of operating system and application domain.

> Status: 0.1.0 in development, unpublished. The engine and macros are not implemented yet.

## Design goals

- Typed capability sets and requirements.
- Separate native capabilities and explicitly opted-in additions.
- Typed errors and declaration macros.
- No external dependencies, unsafe code or allocation in basic checks.

## Workspace architecture

| Crate | Responsibility |
| --- | --- |
| [cap-potentia-core](crates/cap-potentia-core/README.md) | Portable core |
| [cap-potentia](crates/cap-potentia/README.md) | Public facade |

The core is OS-independent. Linux, Windows and macOS are CI targets; system operations belong to consuming libraries.

## Installation

Use a local checkout until the first release.

```toml
[dependencies]
cap-potentia = { path = "../cap-potentia/crates/cap-potentia" }
```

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

Python 3.11+. Add notes under Unreleased in CHANGELOG.md.

```sh
python3 scripts/release.py --bump minor --dry-run
```

Without --publish the script prepares changes locally. Publishing requires Cargo and gh credentials, a clean master branch, archive verification and core-before-facade publication.

## License

[MPL-2.0](LICENSE).
