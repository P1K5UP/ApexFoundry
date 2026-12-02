use apexfoundry_core_prototype::storage_spike::{
    count_samples, create_session, integrity_check, mark_completed, open_database, open_reader,
    read_time_range, write_batch, StoredSample,
};
use std::env;
use std::path::PathBuf;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    let database = args.get(1).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("apexfoundry-storage-spike.sqlite"));
    let sample_count: u64 = args.get(2).map(|s| s.parse()).transpose()?.unwrap_or(250_000);
    let batch_size: usize = args.get(3).map(|s| s.parse()).transpose()?.unwrap_or(1_000);
    if sample_count == 0 || batch_size == 0 {
        return Err("sample_count and batch_size must be greater than zero".into());
    }

    let mut writer = open_database(&database)?;
    let run_id = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
    let session_id = format!("synthetic-{run_id}");
    create_session(&writer, &session_id, "2026-12-02T00:00:00Z")?;
    let started = Instant::now();
    let mut inserted = 0_u64;
    let mut query_count = 0_u64;
    while inserted < sample_count {
        let take = (sample_count - inserted).min(batch_size as u64) as usize;
        let batch: Vec<StoredSample> = (0..take)
            .map(|offset| {
                let index = inserted + offset as u64;
                let speed = 40.0 + ((index % 12_000) as f64 * 0.01);
                StoredSample {
                    monotonic_ns: index * 8_000_000,
                    source_id: 1,
                    source_field_id: 1,
                    source_sequence: Some(index),
                    raw_value: speed,
                    normalized_value: Some(speed),
                    unit_code: 2,
                    quality_flags: if index % 997 == 0 { 1 << 5 } else { 0 },
                }
            })
            .collect();
        let receipt = write_batch(&mut writer, &session_id, &batch)?;
        inserted += receipt.inserted as u64;

        // Separate read-only connection models a live analysis reader.
        let reader = open_reader(&database)?;
        let from = inserted.saturating_sub(10_000) * 8_000_000;
        let to = inserted * 8_000_000;
        let rows = read_time_range(&reader, &session_id, from, to, 500)?;
        query_count += 1;
        if rows.is_empty() {
            return Err("concurrent-reader query unexpectedly returned no rows".into());
        }
        drop(reader);
    }

    let elapsed = started.elapsed();
    let count = count_samples(&writer, &session_id)?;
    let integrity = integrity_check(&writer)?;
    mark_completed(&writer, "synthetic-benchmark")?;
    writer.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;
    let bytes = std::fs::metadata(&database)?.len();

    println!("SQLite storage prototype (synthetic data only)");
    println!("database: {}", database.display());
    println!("session: {session_id}");
    println!("samples requested: {sample_count}");
    println!("samples committed: {count}");
    println!("batch size: {batch_size}");
    println!("concurrent read queries: {query_count}");
    println!("elapsed seconds: {:.3}", elapsed.as_secs_f64());
    println!("write throughput samples/s: {:.0}", count as f64 / elapsed.as_secs_f64());
    println!("database bytes after WAL checkpoint: {bytes}");
    println!("integrity_check: {}", integrity.join("; "));
    if integrity.as_slice() != ["ok"] || count != sample_count {
        return Err("storage verification failed".into());
    }
    Ok(())
}
