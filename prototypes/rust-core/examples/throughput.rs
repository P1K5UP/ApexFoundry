use std::hint::black_box;
use std::time::Instant;

use apexfoundry_core_prototype::apexfoundry_core_run_benchmark;

fn main() {
    println!("ApexFoundry native/WASM parity workload — native Rust");
    println!(
        "release profile; workload and allocations are inside the shared Rust benchmark function"
    );
    for count in [1_000u32, 10_000, 100_000] {
        let iterations = (2_000_000u32 / count).max(20);
        for run in 1..=5 {
            let start = Instant::now();
            let checksum = black_box(apexfoundry_core_run_benchmark(count, iterations));
            let elapsed = start.elapsed();
            println!(
                "n={count:>7} iterations={iterations:>7} run={run} elapsed={:>9.3?} checksum={checksum:.6}",
                elapsed
            );
        }
    }
}
