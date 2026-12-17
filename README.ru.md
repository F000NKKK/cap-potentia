<div align="center">

<a id="top"></a>

# Cap Potentia

### Универсальный движок возможностей для Rust

[![CI](https://github.com/F000NKKK/cap-potentia/actions/workflows/ci.yml/badge.svg)](https://github.com/F000NKKK/cap-potentia/actions/workflows/ci.yml)
[![License: MPL 2.0](https://img.shields.io/badge/license-MPL--2.0-blue.svg)](LICENSE)
[![MSRV](https://img.shields.io/badge/MSRV-1.100-lightgrey.svg)](Cargo.toml)
[![Rust](https://img.shields.io/badge/Rust-2024-orange.svg)](Cargo.toml)

![Linux](https://img.shields.io/badge/Linux-CI-blue)
![Windows](https://img.shields.io/badge/Windows-CI-blue)
![macOS](https://img.shields.io/badge/macOS-CI-blue)

🇺🇸 [English](README.md) | 🇷🇺 **Русский**

[Architecture](ARCHITECTURE.md) • [Changelog](CHANGELOG.md) • [Source](crates/) • [Release tooling](scripts/release.py)

</div>

---

## Обзор

Cap Potentia — фундаментальная библиотека для описания и проверки возможностей независимо от операционной системы и предметной области.

> Статус: версия 0.1.0 в разработке, не опубликована. Движок и макросы ещё не реализованы.

## Цели проекта

- Типобезопасные наборы возможностей и требования.
- Раздельные нативные Capability и явно подключаемые Addition.
- Типизированные ошибки и макросы объявления.
- Без внешних зависимостей, unsafe и аллокаций при базовых проверках.

## Архитектура

| Crate | Назначение |
| --- | --- |
| [cap-potentia-core](crates/cap-potentia-core/README.md) | Переносимое ядро |
| [cap-potentia](crates/cap-potentia/README.md) | Публичный фасад |

Ядро не зависит от ОС. Linux, Windows и macOS проверяются в CI; системные операции принадлежат библиотекам-потребителям.

## Установка

До публикации используйте локальный checkout.

```toml
[dependencies]
cap-potentia = { path = "../cap-potentia/crates/cap-potentia" }
```

## Разработка

```sh
python3 scripts/check_architecture.py --self-test
python3 scripts/check_architecture.py
python3 -B scripts/test_release.py
cargo fmt --all --check
cargo test --workspace --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

## Публикация

Python 3.11+. Добавьте заметки в Unreleased в CHANGELOG.md.

```sh
python3 scripts/release.py --bump minor --dry-run
```

Без --publish скрипт готовит изменения локально. Публикация требует Cargo и gh credentials, чистую master, проверку архивов и публикацию ядра перед фасадом.

## Лицензия

[MPL-2.0](LICENSE).
