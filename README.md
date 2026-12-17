# Cap Potentia

[![CI](https://github.com/F000NKKK/cap-potentia/actions/workflows/ci.yml/badge.svg)](https://github.com/F000NKKK/cap-potentia/actions/workflows/ci.yml)
[![License: MPL 2.0](https://img.shields.io/badge/license-MPL--2.0-blue.svg)](LICENSE)

English | [Русский](README.ru.md)

Portable capability contracts for Rust. Native capabilities and explicit optional additions are distinct. No implicit emulation.

| Crate | Responsibility |
| --- | --- |
| cap-potentia-core | Portable contracts |
| cap-potentia | Public facade |

Initial development, not published. Rust 1.100, edition 2024.

See [Architecture](ARCHITECTURE.md) and [Changelog](CHANGELOG.md).

## Development

```sh
python3 scripts/check_architecture.py
cargo test --workspace --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
```
