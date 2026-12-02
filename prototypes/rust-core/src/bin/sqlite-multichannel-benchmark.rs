use apexfoundry_core_prototype::storage_spike::{
    count_samples, create_session, integrity_check, mark_completed, open_database, open_reader,
    read_time_range, write_batch, StoredSample,
};
use std::env;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const CHANNELS: u32 = 12;
const FRAME_PERIOD_NS: u64 = 8_000_000;
const DEFAULT_FRAMES: u64 = 25_000;
const DEFAULT_BATCH_FRAMES: usize = 250;

fn percentile(values: &mut [u64], percentile: f64) -> u64 {
    if values.is_empty() {
        return 0;
    }
    values.sort_unstable();
    let index = (((values.len() - 1) as f64) * percentile).ceil() as usize;
    values[index.min(values.len() - 1)]
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    let database = args
        .get(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("apexfoundry-multichannel.sqlite"));
    let frames: u64 = args
        .get(2)
        .map(|s| s.parse())
        .transpose()?
        .unwrap_or(DEFAULT_FRAMES);
    let batch_frames: usize = args
        .get(3)
        .map(|s| s.parse())
        .transpose()?
        .unwrap_or(DEFAULT_BATCH_FRAMES);
    if frames == 0 || batch_frames == 0 {
        return Err("frame_count and batch_frames must be greater than zero".into());
    }
    if database.exists() {
        return Err(format!(
            "refusing to overwrite existing database: {}",
            database.display()
        )
        .into());
    }

    let mut writer = open_database(&database)?;
    let run_id = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let session_id = format!("multichannel-{run_id}");
    create_session(&writer, &session_id, "2026-12-02T00:00:00Z")?;

    let latest_committed_ns = Arc::new(AtomicU64::new(0));
    let writer_done = Arc::new(AtomicBool::new(false));
    let reader_latest = Arc::clone(&latest_committed_ns);
    let reader_done = Arc::clone(&writer_done);
    let reader_path = database.clone();
    let reader_session = session_id.clone();
    let query_latencies = Arc::new(Mutex::new(Vec::<u64>::new()));
    let reader_latencies = Arc::clone(&query_latencies);
    let (ready_tx, ready_rx) = mpsc::channel();

    let reader_thread = thread::spawn(move || -> Result<(u64, u64), String> {
        let reader = open_reader(&reader_path).map_err(|e| e.to_string())?;
        ready_tx.send(()).map_err(|e| e.to_string())?;
        let mut query_count = 0_u64;
        let mut rows_seen = 0_u64;
        loop {
            let latest = reader_latest.load(Ordering::Acquire);
            if latest > 0 {
                let from = latest.saturating_sub(100 * FRAME_PERIOD_NS);
                let started = Instant::now();
                let rows = read_time_range(
                    &reader,
                    &reader_session,
                    from,
                    latest,
                    100 * CHANNELS as usize,
                )
                .map_err(|e| e.to_string())?;
                reader_latencies
                    .lock()
                    .map_err(|e| e.to_string())?
                    .push(started.elapsed().as_micros() as u64);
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

    ready_rx.recv()?;
    thread::sleep(Duration::from_millis(5));

    let mut commit_latencies = Vec::<u64>::new();
    let started = Instant::now();
    let mut inserted_frames = 0_u64;
    while inserted_frames < frames {
        let take_frames = (frames - inserted_frames).min(batch_frames as u64) as usize;
        let mut batch = Vec::with_capacity(take_frames * CHANNELS as usize);
        for offset in 0..take_frames {
            let frame = inserted_frames + offset as u64;
            let timestamp = frame * FRAME_PERIOD_NS;
            for channel in 0..CHANNELS {
                let raw = match channel {
                    0 => 40.0 + (frame % 12_000) as f64 * 0.01,
                    1 => (frame % 10_000) as f64 * 0.1,
                    2 => (frame % 100) as f64 / 100.0,
                    3 => 900.0 + (frame % 2_500) as f64,
                    4..=7 => 20.0 + ((frame + channel as u64 * 17) % 600) as f64 * 0.05,
                    8 => 70.0 + (frame % 300) as f64 * 0.1,
                    9 => (frame % 360) as f64,
                    10 => 1.0 + (frame % 6) as f64,
                    _ => (frame % 1_000) as f64 * 0.01,
                };
                batch.push(StoredSample {
                    monotonic_ns: timestamp,
                    source_id: 1,
                    source_field_id: channel + 1,
                    source_sequence: Some(frame),
                    raw_value: raw,
                    normalized_value: Some(raw),
                    unit_code: channel + 1,
                    quality_flags: if frame % 997 == 0 { 1 << 5 } else { 0 },
                });
            }
        }
        let commit_started = Instant::now();
        let receipt = write_batch(&mut writer, &session_id, &batch)?;
        commit_latencies.push(commit_started.elapsed().as_micros() as u64);
        inserted_frames += take_frames as u64;
        latest_committed_ns.store(receipt.last_monotonic_ns, Ordering::Release);
    }

    let elapsed = started.elapsed();
    writer_done.store(true, Ordering::Release);
    let (reader_queries, reader_rows_seen) = reader_thread
        .join()
        .map_err(|_| "reader thread panicked")?
        .map_err(|e| format!("reader failed: {e}"))?;

    let expected_rows = frames * CHANNELS as u64;
    let committed_rows = count_samples(&writer, &session_id)?;
    let integrity = integrity_check(&writer)?;
    mark_completed(&writer, &session_id)?;
    writer.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;
    let database_bytes = std::fs::metadata(&database)?.len();

    let mut reader_us = query_latencies.lock().map_err(|e| e.to_string())?.clone();
    let reader_p50 = percentile(&mut reader_us, 0.50);
    let reader_p95 = percentile(&mut reader_us, 0.95);
    let reader_p99 = percentile(&mut reader_us, 0.99);
    let commit_p50 = percentile(&mut commit_latencies, 0.50);
    let commit_p95 = percentile(&mut commit_latencies, 0.95);
    let commit_p99 = percentile(&mut commit_latencies, 0.99);

    println!("SQLite multi-channel storage benchmark (synthetic data only)");
    println!("database: {}", database.display());
    println!("session: {session_id}");
    println!("frames requested: {frames}");
    println!("channels per frame: {CHANNELS}");
    println!("expected rows: {expected_rows}");
    println!("rows committed: {committed_rows}");
    println!(
        "batch size: {batch_frames} frames ({} rows)",
        batch_frames * CHANNELS as usize
    );
    println!("simultaneous reader queries: {reader_queries}");
    println!("reader rows observed: {reader_rows_seen}");
    println!("elapsed seconds: {:.3}", elapsed.as_secs_f64());
    println!(
        "write throughput rows/s: {:.0}",
        committed_rows as f64 / elapsed.as_secs_f64()
    );
    println!("write commit latency us p50/p95/p99: {commit_p50}/{commit_p95}/{commit_p99}");
    println!("read query latency us p50/p95/p99: {reader_p50}/{reader_p95}/{reader_p99}");
    println!("database bytes after WAL checkpoint: {database_bytes}");
    println!("integrity_check: {}", integrity.join("; "));
    println!(
        "queue/backpressure: not measured (direct synchronous batch writer; no acquisition queue)"
    );
    println!("memory: not measured by this harness");

    if integrity.as_slice() != ["ok"]
        || committed_rows != expected_rows
        || reader_queries == 0
        || reader_rows_seen == 0
    {
        return Err("multi-channel storage verification failed".into());
    }
    Ok(())
}
