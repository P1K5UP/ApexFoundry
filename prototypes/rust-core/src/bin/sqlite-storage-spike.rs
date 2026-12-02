use apexfoundry_core_prototype::storage_spike::{
    count_samples, create_session, integrity_check, mark_completed, open_database, open_reader,
    read_time_range, write_batch, StoredSample,
};
use std::env;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    let database = args
        .get(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("apexfoundry-storage-spike.sqlite"));
    let sample_count: u64 = args
        .get(2)
        .map(|s| s.parse())
        .transpose()?
        .unwrap_or(250_000);
    let batch_size: usize = args.get(3).map(|s| s.parse()).transpose()?.unwrap_or(1_000);
    if sample_count == 0 || batch_size == 0 {
        return Err("sample_count and batch_size must be greater than zero".into());
    }

    let mut writer = open_database(&database)?;
    let run_id = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let session_id = format!("synthetic-{run_id}");
    create_session(&writer, &session_id, "2026-12-02T00:00:00Z")?;

    // Keep one read-only connection open in a dedicated thread while the writer
    // commits batches. The reader polls the latest committed timestamp.
    let latest_committed_ns = Arc::new(AtomicU64::new(0));
    let writer_done = Arc::new(AtomicBool::new(false));
    let reader_latest = Arc::clone(&latest_committed_ns);
    let reader_done = Arc::clone(&writer_done);
    let reader_path = database.clone();
    let reader_session = session_id.clone();
    let (ready_tx, ready_rx) = mpsc::channel();

    let reader_thread = thread::spawn(move || -> Result<(u64, u64), String> {
        let reader = open_reader(&reader_path).map_err(|error| error.to_string())?;
        ready_tx.send(()).map_err(|error| error.to_string())?;
        let mut query_count = 0_u64;
        let mut rows_seen = 0_u64;

        loop {
            let latest = reader_latest.load(Ordering::Acquire);
            if latest > 0 {
                let from = latest.saturating_sub(10_000 * 8_000_000);
                let rows = read_time_range(&reader, &reader_session, from, latest, 500)
                    .map_err(|error| error.to_string())?;
                query_count += 1;
                rows_seen += rows.len() as u64;
            }

            if reader_done.load(Ordering::Acquire) {
                break;
            }
            thread::sleep(Duration::from_millis(1));
        }

        Ok((query_count, rows_seen))
    });

    // Ensure the persistent reader connection exists before timing writes.
    ready_rx.recv()?;
    thread::sleep(Duration::from_millis(5));

    let started = Instant::now();
    let mut inserted = 0_u64;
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
        latest_committed_ns.store(receipt.last_monotonic_ns, Ordering::Release);
    }

    let elapsed = started.elapsed();
    writer_done.store(true, Ordering::Release);
    let (reader_queries, reader_rows_seen) = reader_thread
        .join()
        .map_err(|_| "reader thread panicked")?
        .map_err(|error| format!("reader failed: {error}"))?;

    let count = count_samples(&writer, &session_id)?;
    let integrity = integrity_check(&writer)?;
    mark_completed(&writer, &session_id)?;
    writer.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;
    let bytes = std::fs::metadata(&database)?.len();

    println!("SQLite storage prototype (synthetic data only; sustained reader/writer)");
    println!("database: {}", database.display());
    println!("session: {session_id}");
    println!("samples requested: {sample_count}");
    println!("samples committed: {count}");
    println!("batch size: {batch_size}");
    println!("simultaneous reader queries: {reader_queries}");
    println!("reader rows observed: {reader_rows_seen}");
    println!("elapsed seconds: {:.3}", elapsed.as_secs_f64());
    println!(
        "write throughput samples/s: {:.0}",
        count as f64 / elapsed.as_secs_f64()
    );
    println!("database bytes after WAL checkpoint: {bytes}");
    println!("integrity_check: {}", integrity.join("; "));

    if integrity.as_slice() != ["ok"]
        || count != sample_count
        || reader_queries == 0
        || reader_rows_seen == 0
    {
        return Err(
            "storage verification failed (row count, reader activity or integrity check)".into(),
        );
    }
    Ok(())
}
