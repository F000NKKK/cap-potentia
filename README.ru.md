<div align="center">

<a id="top"></a>

# Cap Potentia

### Универсальный движок возможностей для Rust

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

🇺🇸 [English](README.md) | 🇷🇺 **Русский**

[crates.io](https://crates.io/crates/cap-potentia) • [API docs](https://docs.rs/cap-potentia) • [Architecture](ARCHITECTURE.md) • [Changelog](CHANGELOG.md) • [Source](crates/) • [Release tooling](scripts/release.py)

</div>

---

## Обзор

Cap Potentia — фундаментальная библиотека для описания и проверки возможностей независимо от операционной системы и предметной области.

> Опубликована версия 0.1.0.

- Раздельные типы и макросы для нативных возможностей и явно подключаемых расширений.
- Обязательные флаги, альтернативы и вложенные логические выражения на одном снимке.
- Поддержка, готовность и разрешение проверяются раздельно. Движок не выдаёт разрешений и не выполняет операции.
- Ядро работает в `no_std`, без сторонних зависимостей и выделения памяти в куче.

См. [проверяемый пример](crates/cap-potentia/README.md).

## Архитектура

| Crate | Назначение |
| --- | --- |
| [cap-potentia-core](crates/cap-potentia-core/README.md) | Переносимое ядро |
| [cap-potentia](crates/cap-potentia/README.md) | Публичный фасад |

Ядро не зависит от ОС. Linux, Windows и macOS проверяются в CI; системные операции принадлежат библиотекам-потребителям.

## Установка

Установка из crates.io (Rust 1.100.0+, edition 2024).

```toml
[dependencies]
cap-potentia = "0.1.0"
```

## Быстрый старт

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

Расширенный пример с additions, Snapshot и Availability: [cap-potentia](crates/cap-potentia/README.md).

## Документация

| Crate | crates.io | docs.rs |
| --- | --- | --- |
| cap-potentia | [Registry](https://crates.io/crates/cap-potentia) | [API](https://docs.rs/cap-potentia) |
| cap-potentia-core | [Registry](https://crates.io/crates/cap-potentia-core) | [API](https://docs.rs/cap-potentia-core) |

## Производительность

На Linux x86-64 (AMD EPYC 9V74, Rust 1.100.0) перебор флагов в измеренном сценарии в 4,33 раза быстрее bitflags 2.13.2. Базовые операции сопоставимы. [Все 10 сценариев, ревизия и ограничения сравнения](benchmarks/comparison/README.md#reported-linux-baseline).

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

Python 3.11+ и Rust 1.100+. Чтобы проверить план следующего минорного релиза и собрать оба архива без загрузки:

```sh
python3 scripts/release.py --bump minor --publish --dry-run
cargo package --workspace
```

Пробный запуск не меняет файлы. Для следующих версий внесите изменения в
`Unreleased` и проверьте план через `--bump patch|minor|major --dry-run`.
Для публикации нужны чистая ветка `master` на вершине `origin/master` и
авторизация Cargo и GitHub. Скрипт проверяет и публикует сначала ядро, затем
фасад, после чего создаёт тег и релиз GitHub.

## Лицензия

[MPL-2.0](LICENSE).

## Вычисление выражений

`Requirements` предназначен для обязательных и альтернативных требований.
`capability_matches!` вычисляет статические условия напрямую с сокращённым
вычислением. `Expression` и `capability_expr!` используют заимствованное дерево.
`PreparedExpression` предварительно вычисляет до 64 комбинаций шести независимых
флагов без выделения памяти. Проверка возвращает `None` для наборов вне выбранного
домена или частичных групп флагов. Выигрыш зависит от стоимости подготовки и
числа повторных проверок.
