use std::{hint::black_box, time::Instant};

use cap_potentia::prelude::*;

capabilities! { pub Native: u64 { READ = 1, WRITE = 2, WATCH = 4 } }

bitflags::bitflags! {
    #[derive(Clone, Copy)]
    struct Baseline: u64 {
        const READ = 1;
        const WRITE = 2;
        const WATCH = 4;
    }
}

fn measure<T>(label: &str, iterations: u64, mut operation: impl FnMut(u64) -> T) {
    for i in 0..100_000 {
        black_box(operation(i));
    }
    let start = Instant::now();
    for i in 0..iterations {
        black_box(operation(i));
    }
    println!(
        "{label}: {:.3} ns/op",
        start.elapsed().as_secs_f64() * 1e9 / iterations as f64
    );
}

fn main() {
    let n = 10_000_000;
    let native_sets: [Native; 8] = core::array::from_fn(|i| Native::from_bits(i as u64).unwrap());
    let baseline_sets: [Baseline; 8] =
        core::array::from_fn(|i| Baseline::from_bits(i as u64).unwrap());
    let requirement = Requirements::all(Native::READ).with_any(Native::WRITE | Native::WATCH);
    for i in 0..8 {
        let expected = baseline_sets[i].contains(Baseline::READ)
            && baseline_sets[i].intersects(Baseline::WRITE | Baseline::WATCH);
        assert_eq!(requirement.evaluate(native_sets[i]).is_ok(), expected);
        let available = native_sets[i];
        let expected = baseline_sets[i].contains(Baseline::READ)
            && (baseline_sets[i].contains(Baseline::WRITE)
                || !baseline_sets[i].intersects(Baseline::WATCH));
        assert_eq!(
            capability_matches!(available; and(all(Native::READ), or(all(Native::WRITE), not(any(Native::WATCH))))),
            expected
        );
    }
    let expression = capability_expr!(and(
        all(Native::READ),
        or(all(Native::WRITE), not(any(Native::WATCH)))
    ));
    measure("preparation (potentia only)", 1_000_000, |_| {
        PreparedExpression::new(
            black_box(&expression),
            black_box([Native::READ, Native::WRITE, Native::WATCH]),
        )
        .unwrap()
    });
    for round in 0..6 {
        println!("round {}", round + 1);
        let native = || {
            measure("potentia prepared contains", n, |i| {
                black_box(native_sets[(i & 7) as usize]).contains(black_box(Native::READ))
            });
            measure("potentia compound requirement", n, |i| {
                black_box(requirement)
                    .evaluate(black_box(native_sets[(i & 7) as usize]))
                    .is_ok()
            });
            measure("potentia contextual check", n, |i| {
                let ready = black_box(native_sets[(i & 7) as usize]);
                let authorized = black_box(native_sets[((i >> 3) & 7) as usize]);
                Availability::new(Native::ALL, ready, authorized)
                    .unwrap()
                    .require(black_box(Native::READ))
                    .is_ok()
            });
            measure("potentia diagnostic", n, |i| {
                let available = black_box(native_sets[(i & 7) as usize]);
                black_box(requirement)
                    .evaluate(available)
                    .err()
                    .map(|error| {
                        (
                            error.missing_all.bits(),
                            error.unsatisfied_any.bits(),
                            error.available.bits(),
                        )
                    })
            });
            let expression = capability_expr!(and(
                all(Native::READ),
                or(all(Native::WRITE), not(any(Native::WATCH)))
            ));
            measure("potentia nested expression", n, |i| {
                black_box(&expression).matches(black_box(native_sets[(i & 7) as usize]))
            });
            let prepared =
                PreparedExpression::new(&expression, [Native::READ, Native::WRITE, Native::WATCH])
                    .unwrap();
            measure("potentia prepared expression", n, |i| {
                black_box(&prepared)
                    .matches(black_box(native_sets[(i & 7) as usize]))
                    .unwrap()
            });
            measure("potentia static expression", n, |i| {
                let available = black_box(native_sets[(i & 7) as usize]);
                capability_matches!(available; and(all(Native::READ), or(all(Native::WRITE), not(any(Native::WATCH)))))
            });
            measure("potentia enumerate", n, |i| {
                black_box(native_sets[(i & 7) as usize])
                    .enabled()
                    .fold(0u64, |mask, flag| mask | flag.value.bits())
            });
            measure("potentia contains", n, |i| {
                Native::from_bits(black_box(i & 7))
                    .unwrap()
                    .contains(Native::READ)
            });
            measure("potentia union/intersection", n, |i| {
                Native::from_bits(black_box(i & 7))
                    .unwrap()
                    .union(Native::READ)
                    .intersection(Native::WRITE)
                    .bits()
            });
        };
        let baseline = || {
            measure("bitflags prepared contains", n, |i| {
                black_box(baseline_sets[(i & 7) as usize]).contains(black_box(Baseline::READ))
            });
            measure("bitflags compound requirement", n, |i| {
                let available = black_box(baseline_sets[(i & 7) as usize]);
                let mandatory = black_box(Baseline::READ);
                let alternatives = black_box(Baseline::WRITE | Baseline::WATCH);
                available.contains(mandatory) && available.intersects(alternatives)
            });
            measure("bitflags contextual check", n, |i| {
                let ready = black_box(baseline_sets[(i & 7) as usize]);
                let authorized = black_box(baseline_sets[((i >> 3) & 7) as usize]);
                let supported = Baseline::all();
                assert!(supported.contains(ready | authorized));
                (supported & ready & authorized).contains(black_box(Baseline::READ))
            });
            measure("bitflags diagnostic", n, |i| {
                let available = black_box(baseline_sets[(i & 7) as usize]);
                let mandatory = black_box(Baseline::READ);
                let alternatives = black_box(Baseline::WRITE | Baseline::WATCH);
                let missing = mandatory - available;
                let unsatisfied = if available.intersects(alternatives) {
                    Baseline::empty()
                } else {
                    alternatives
                };
                if missing.is_empty() && unsatisfied.is_empty() {
                    None
                } else {
                    Some((missing.bits(), unsatisfied.bits(), available.bits()))
                }
            });
            measure("bitflags nested expression", n, |i| {
                let available = black_box(baseline_sets[(i & 7) as usize]);
                available.contains(Baseline::READ)
                    && (available.contains(Baseline::WRITE)
                        || !available.intersects(Baseline::WATCH))
            });
            measure("bitflags prepared expression", n, |i| {
                let available = black_box(baseline_sets[(i & 7) as usize]);
                available.contains(Baseline::READ)
                    && (available.contains(Baseline::WRITE)
                        || !available.intersects(Baseline::WATCH))
            });
            measure("bitflags static expression", n, |i| {
                let available = black_box(baseline_sets[(i & 7) as usize]);
                available.contains(Baseline::READ)
                    && (available.contains(Baseline::WRITE)
                        || !available.intersects(Baseline::WATCH))
            });
            measure("bitflags enumerate", n, |i| {
                black_box(baseline_sets[(i & 7) as usize])
                    .iter_names()
                    .fold(0u64, |mask, (_, flag)| mask | flag.bits())
            });
            measure("bitflags contains", n, |i| {
                Baseline::from_bits(black_box(i & 7))
                    .unwrap()
                    .contains(Baseline::READ)
            });
            measure("bitflags union/intersection", n, |i| {
                Baseline::from_bits(black_box(i & 7))
                    .unwrap()
                    .union(Baseline::READ)
                    .intersection(Baseline::WRITE)
                    .bits()
            });
        };
        if round % 2 == 0 {
            native();
            baseline();
        } else {
            baseline();
            native();
        }
    }
}
