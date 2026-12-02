//! Disposable M1 prototype: a small, UI-independent Rust domain core.
//!
//! This crate intentionally has no third-party dependencies. It preserves raw
//! observations, requires explicit units for normalized values, and excludes
//! invalid or unverified samples from numerical summaries.
//!
//! No unsafe blocks or operations are used. The C ABI export is deliberately
//! narrow and exists only to verify that both compilation targets expose the
//! same prototype contract.

pub mod companion_protocol;

// Storage is native-only; the browser/WASM core has no SQLite or filesystem dependency.
#[cfg(not(target_arch = "wasm32"))]
pub mod storage_spike;

/// Prototype contract version. This is not yet a product schema version.
pub const CORE_CONTRACT_VERSION: u32 = 1;

/// Canonical unit identifiers understood by this prototype.
/// Unknown or unverified Assetto Corsa fields must use Unit::Unknown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Unit {
    Unknown = 0,
    MeterPerSecond = 1,
    KilometerPerHour = 2,
    RadianPerSecond = 3,
    Second = 4,
    Pascal = 5,
    Celsius = 6,
    Percent = 7,
}

impl Unit {
    pub fn from_code(code: u32) -> Option<Self> {
        match code {
            0 => Some(Self::Unknown),
            1 => Some(Self::MeterPerSecond),
            2 => Some(Self::KilometerPerHour),
            3 => Some(Self::RadianPerSecond),
            4 => Some(Self::Second),
            5 => Some(Self::Pascal),
            6 => Some(Self::Celsius),
            7 => Some(Self::Percent),
            _ => None,
        }
    }
}

/// Bit flags describing why an observation may be unsuitable for analysis.
pub mod quality {
    pub const NONE: u32 = 0;
    pub const NON_FINITE: u32 = 1 << 0;
    pub const SOURCE_STALE: u32 = 1 << 1;
    pub const TIMESTAMP_UNCERTAIN: u32 = 1 << 2;
    pub const UNIT_UNKNOWN: u32 = 1 << 3;
    pub const OUTSIDE_VALIDATED_RANGE: u32 = 1 << 4;
    pub const REJECTED_FROM_CALCULATION: u32 = 1 << 5;
    pub const INTERPOLATED: u32 = 1 << 6;
}

/// One source observation. Raw values are retained even when normalization
/// is unavailable. Timestamps are monotonic nanoseconds within one clock epoch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    pub monotonic_ns: u64,
    pub source_id: u32,
    pub source_field_id: u32,
    pub source_sequence: Option<u64>,
    pub raw_value: f64,
    pub normalized_value: Option<f64>,
    pub unit: Unit,
    pub quality_flags: u32,
}

impl Sample {
    /// Returns true only when the sample has a finite normalized value,
    /// a known unit, and no blocking quality flags.
    pub fn is_usable_for_numeric_analysis(&self) -> bool {
        const BLOCKING: u32 = quality::NON_FINITE
            | quality::SOURCE_STALE
            | quality::TIMESTAMP_UNCERTAIN
            | quality::UNIT_UNKNOWN
            | quality::OUTSIDE_VALIDATED_RANGE
            | quality::REJECTED_FROM_CALCULATION;

        self.raw_value.is_finite()
            && self
                .normalized_value
                .map_or(false, |value| value.is_finite())
            && self.unit != Unit::Unknown
            && (self.quality_flags & BLOCKING) == 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoreError {
    EmptyInput,
    NoUsableSamples,
    MixedUnits,
    NonFiniteAggregate,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChannelSummary {
    pub unit: Unit,
    pub input_count: usize,
    pub valid_count: usize,
    pub rejected_count: usize,
    pub minimum: f64,
    pub maximum: f64,
    pub mean: f64,
}

/// Summarizes normalized values only. Raw values are never silently treated
/// as normalized values, and rejected samples are counted rather than hidden.
pub fn summarize(samples: &[Sample]) -> Result<ChannelSummary, CoreError> {
    if samples.is_empty() {
        return Err(CoreError::EmptyInput);
    }

    let mut unit: Option<Unit> = None;
    let mut valid_count = 0usize;
    let mut rejected_count = 0usize;
    let mut minimum = f64::INFINITY;
    let mut maximum = f64::NEG_INFINITY;
    let mut sum = 0.0f64;

    for sample in samples {
        if !sample.is_usable_for_numeric_analysis() {
            rejected_count += 1;
            continue;
        }

        match unit {
            None => unit = Some(sample.unit),
            Some(existing) if existing != sample.unit => {
                return Err(CoreError::MixedUnits);
            }
            Some(_) => {}
        }

        let value = sample.normalized_value.unwrap_or(f64::NAN);
        minimum = minimum.min(value);
        maximum = maximum.max(value);
        sum += value;
        if !sum.is_finite() {
            return Err(CoreError::NonFiniteAggregate);
        }
        valid_count += 1;
    }

    if valid_count == 0 {
        return Err(CoreError::NoUsableSamples);
    }

    Ok(ChannelSummary {
        unit: unit.unwrap_or(Unit::Unknown),
        input_count: samples.len(),
        valid_count,
        rejected_count,
        minimum,
        maximum,
        mean: sum / valid_count as f64,
    })
}

/// Executes the deterministic prototype workload through the real aggregation
/// path. This narrow C ABI is for native/WASM parity and throughput experiments
/// only; it is not a product API. Returns NaN for zero-sized workloads.
#[no_mangle]
pub extern "C" fn apexfoundry_core_run_benchmark(sample_count: u32, iterations: u32) -> f64 {
    if sample_count == 0 || iterations == 0 {
        return f64::NAN;
    }

    let samples: Vec<Sample> = (0..sample_count)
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
        .collect();

    let mut checksum = 0.0_f64;
    for _ in 0..iterations {
        let Ok(summary) = summarize(std::hint::black_box(&samples)) else {
            return f64::NAN;
        };
        checksum += std::hint::black_box(summary.mean);
    }
    std::hint::black_box(checksum)
}

/// A stable C ABI version probe for native and WebAssembly build experiments.
#[no_mangle]
pub extern "C" fn apexfoundry_core_contract_version() -> u32 {
    CORE_CONTRACT_VERSION
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(value: f64, unit: Unit, timestamp: u64) -> Sample {
        Sample {
            monotonic_ns: timestamp,
            source_id: 1,
            source_field_id: 1,
            source_sequence: Some(timestamp),
            raw_value: value,
            normalized_value: Some(value),
            unit,
            quality_flags: quality::NONE,
        }
    }

    #[test]
    fn summarizes_only_usable_values() {
        let samples = [
            sample(10.0, Unit::KilometerPerHour, 1),
            sample(20.0, Unit::KilometerPerHour, 2),
            Sample {
                quality_flags: quality::REJECTED_FROM_CALCULATION,
                ..sample(999.0, Unit::KilometerPerHour, 3)
            },
        ];

        let result = summarize(&samples).unwrap();
        assert_eq!(result.input_count, 3);
        assert_eq!(result.valid_count, 2);
        assert_eq!(result.rejected_count, 1);
        assert_eq!(result.minimum, 10.0);
        assert_eq!(result.maximum, 20.0);
        assert_eq!(result.mean, 15.0);
        assert_eq!(result.unit, Unit::KilometerPerHour);
    }

    #[test]
    fn unknown_units_are_not_analysed() {
        let samples = [sample(42.0, Unit::Unknown, 1)];
        assert_eq!(summarize(&samples), Err(CoreError::NoUsableSamples));
    }

    #[test]
    fn mixed_units_are_rejected() {
        let samples = [
            sample(10.0, Unit::MeterPerSecond, 1),
            sample(36.0, Unit::KilometerPerHour, 2),
        ];
        assert_eq!(summarize(&samples), Err(CoreError::MixedUnits));
    }

    #[test]
    fn non_finite_values_are_rejected() {
        let samples = [sample(f64::NAN, Unit::Celsius, 1)];
        assert_eq!(summarize(&samples), Err(CoreError::NoUsableSamples));
    }

    #[test]
    fn empty_input_is_distinct_from_invalid_input() {
        assert_eq!(summarize(&[]), Err(CoreError::EmptyInput));
    }

    #[test]
    fn aggregate_overflow_is_rejected() {
        let samples = [
            sample(f64::MAX, Unit::Pascal, 1),
            sample(f64::MAX, Unit::Pascal, 2),
        ];
        assert_eq!(summarize(&samples), Err(CoreError::NonFiniteAggregate));
    }

    #[test]
    fn unknown_unit_codes_are_not_mapped() {
        assert_eq!(Unit::from_code(99), None);
    }

    #[test]
    fn contract_version_is_stable() {
        assert_eq!(apexfoundry_core_contract_version(), 1);
    }
}
