use std::hint::black_box;
use std::time::{Duration, Instant};

use apexfoundry_core_prototype::{summarize, quality, Sample, Unit};

fn workload(count: usize) -> Vec<Sample> {
    (0..count)
        .map(|index| {
            let value = 80.0 + ((index % 1_000) as f64 * 0.125);
            Sample {
                monotonic_ns: (index as u64) * 8_000_000,
                source_id: 1,
                source_field_id: 1,
                source_sequence: Some(index as u64),
                raw_value: value,
                normalized_value: Some(value),
                unit: Unit::KilometerPerHour,
                quality_flags: if index % 97 == 0 {
                    quality::REJECTED_FROM_CALCULATION
                } else {
                    quality::NONE
                },
            }
        })
        .collect()
}

fn run_case(count: usize) {
    let samples = workload(count);
    let iterations = (2_000_000usize / count).max(20);
    let mut checksum = 0.0f64;

    // Warm-up: exercise the same code path before timing.
    for _ in 0..5 {
        let result = summarize(black_box(&samples)).expect("valid benchmark workload");
        checksum += black_box(result.mean);
    }

    let start = Instant::now();
    for _ in 0..iterations {
        let result = summarize(black_box(&samples)).expect("valid benchmark workload");
        checksum += black_box(result.mean);
    }
    let elapsed = start.elapsed();
    let processed_samples = count.saturating_mul(iterations);
    let seconds = elapsed.as_secs_f64();
    let samples_per_second = if seconds > 0.0 {
        processed_samples as f64 / seconds
    } else {
        f64::INFINITY
    };
    let ns_per_call = elapsed.as_nanos() as f64 / iterations as f64;

    println!(
        "n={count:>7} iterations={iterations:>7} elapsed={:>9.3?} ns/call={ns_per_call:>12.1} samples/s={samples_per_second:>14.0} checksum={checksum:.3}",
        elapsed
    );
    std::hint::black_box(checksum);
}

fn main() {
    println!("ApexFoundry disposable Rust core throughput benchmark");
    println!("profile=release; workload=deterministic; invalid-sample-rate~1.03%");
    println!("This measures summarize() throughput, not end-to-end telemetry latency.");
    let _minimum_duration = Duration::from_secs(0);
    for count in [1_000usize, 10_000, 100_000] {
        run_case(count);
    }
}
