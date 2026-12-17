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
    println!("{label}: {:.3} ns/op", start.elapsed().as_secs_f64() * 1e9 / iterations as f64);
}

fn main() {
    let n = 10_000_000;
    for round in 0..6 {
        println!("round {}", round + 1);
        let native = || {
            measure("potentia contains", n, |i| {
                Native::from_bits(black_box(i & 7)).unwrap().contains(Native::READ)
            });
            measure("potentia union/intersection", n, |i| {
                Native::from_bits(black_box(i & 7)).unwrap()
                    .union(Native::READ).intersection(Native::WRITE).bits()
            });
        };
        let baseline = || {
            measure("bitflags contains", n, |i| {
                Baseline::from_bits(black_box(i & 7)).unwrap().contains(Baseline::READ)
            });
            measure("bitflags union/intersection", n, |i| {
                Baseline::from_bits(black_box(i & 7)).unwrap()
                    .union(Baseline::READ).intersection(Baseline::WRITE).bits()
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
