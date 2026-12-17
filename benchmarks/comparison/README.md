# Capability comparison

Run from the repository root:

```sh
cargo run --release --locked --manifest-path benchmarks/comparison/Cargo.toml
```

The isolated workspace compares Cap Potentia with bitflags using u64 masks.
Each scenario warms up for 100,000 iterations and measures 10,000,000
iterations in six rounds, alternating library order.

## Interpretation

Compare medians of the six samples for each scenario on the same machine.
Report the individual samples, median, compiler version, CPU, OS, and commit.
Use a fixed CPU and quiet machine where practical. Do not compare absolute
latencies between different hosted runner machines.

Prepared-mask checks include array indexing and black_box overhead.
Decode checks additionally include strict mask validation. Compound checks
compare boolean outcomes; diagnostic checks retain equivalent missing,
alternative and available masks. Nested expressions compare a borrowed
expression tree against a specialized predicate, not two expression engines.
Enumeration measures reconstruction of the enabled mask through iterators,
not string formatting or allocation.

The CI workflow stores raw output per OS. No performance threshold is
enforced until repeated measurements establish a stable baseline.
Production crates do not depend on bitflags.

## Reported Linux baseline

User-reported measurements at [dc2bb86](https://github.com/F000NKKK/cap-potentia/commit/dc2bb861800db8abb6c1097f6684dfd747b23318), unmodified checkout. Linux x86-64, AMD EPYC 9V74, Rust 1.100.0, one logical CPU, bitflags 2.13.2. Medians of 24 measurements per scenario, ns/op (lower is better).

| Scenario | Cap Potentia | bitflags |
| --- | ---: | ---: |
| Decode and contains | 0.556 | 0.556 |
| Prepared mask contains | 0.841 | 0.843 |
| Union/intersection | 0.557 | 0.566 |
| Compound requirement | 1.116 | 1.114 |
| Contextual check | 1.119 | 1.128 |
| Diagnostic | 1.960 | 1.954 |
| Enabled flag enumeration | 0.563 | 2.439 |
| Static expression | 0.564 | 0.675 |
| Prepared expression | 1.686 | 0.692 |
| Nested tree | 9.130 | 0.685 |

Preparation costs 71.8 ns; compared with the borrowed tree, the measured break-even is 10 checks. The bitflags expression baselines are specialized predicates, not general-purpose expression engines. Enumeration is 4.33x faster in this workload. Raw samples were not supplied; these are reported medians, not independently reproduced results. No cross-platform performance claim is made.
