# cap-potentia-core

Version 0.1.0. Portable, dependency-free capability contracts for `no_std`.

The core defines typed sets, native and addition providers, requirements,
borrowed Boolean expressions and contextual availability. It does not probe
the system, authorize requests or activate additions.

Applications normally import [cap-potentia](https://github.com/F000NKKK/cap-potentia/tree/master/crates/cap-potentia),
which re-exports this API and carries the tested getting-started example.
