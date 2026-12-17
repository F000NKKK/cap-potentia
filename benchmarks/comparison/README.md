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
