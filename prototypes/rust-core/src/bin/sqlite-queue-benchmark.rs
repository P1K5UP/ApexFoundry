use apexfoundry_core_prototype::storage_spike::{
    count_samples, create_session, integrity_check, mark_completed, open_database, write_batch,
    StoredSample,
};
use std::env;
use std::path::PathBuf;
use std::sync::mpsc::{self, SyncSender, TrySendError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const CHANNELS: u32 = 12;
const DEFAULT_FRAMES: u64 = 250_000;
const DEFAULT_BATCH_FRAMES: usize = 250;
const QUEUE_CAPACITY_BATCHES: usize = 8;

#[derive(Default)]
struct QueueStats {
    depth: usize,
    high_water_batches: usize,
    full_retries: u64,
    backpressure_wait_ns: u128,
}

fn percentile(values: &mut [u64], percentile: f64) -> u64 {
    if values.is_empty() {
        return 0;
    }
    values.sort_unstable();
    let index = (((values.len() - 1) as f64) * percentile).ceil() as usize;
    values[index.min(values.len() - 1)]
}

fn enqueue_with_backpressure(
    sender: &SyncSender<Vec<StoredSample>>,
    mut batch: Vec<StoredSample>,
    stats: &Mutex<QueueStats>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut blocked_since: Option<Instant> = None;
    loop {
        // Keep the accounting lock across try_send so the consumer cannot
        // decrement the queue depth before a successful send is recorded.
        let mut current = stats.lock().map_err(|_| "queue stats mutex poisoned")?;
        match sender.try_send(batch) {
            Ok(()) => {
                current.depth += 1;
                current.high_water_batches = current.high_water_batches.max(current.depth);
                if let Some(started) = blocked_since {
                    current.backpressure_wait_ns += started.elapsed().as_nanos();
                }
                return Ok(());
            }
            Err(TrySendError::Full(returned)) => {
                current.full_retries += 1;
                batch = returned;
                drop(current);
                blocked_since.get_or_insert_with(Instant::now);
                thread::sleep(Duration::from_micros(100));
            }
            Err(TrySendError::Disconnected(_)) => {
                return Err("SQLite writer queue disconnected".into());
            }
        }
    }
}

fn make_batch(first_frame: u64, frame_count: usize) -> Vec<StoredSample> {
    let mut batch = Vec::with_capacity(frame_count * CHANNELS as usize);
    for offset in 0..frame_count {
        let frame = first_frame + offset as u64;
        let timestamp = frame * 8_000_000;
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
    batch
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    let database = args
        .get(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("apexfoundry-queue-benchmark.sqlite"));
    let frames: u64 = args
        .get(2)
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(DEFAULT_FRAMES);
    let batch_frames: usize = args
        .get(3)
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(DEFAULT_BATCH_FRAMES);
    let writer_delay_ms: u64 = args
        .get(4)
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(0);

    if frames == 0 || batch_frames == 0 {
        return Err("frame_count and batch_frames must be greater than zero".into());
    }
    if writer_delay_ms > 60_000 {
        return Err("writer_delay_ms must not exceed 60000".into());
    }
    if database.exists() {
        return Err(format!(
            "refusing to overwrite existing database: {}",
            database.display()
        )
        .into());
    }

    let run_id = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let session_id = format!("queue-benchmark-{run_id}");
    let setup = open_database(&database)?;
    create_session(&setup, &session_id, "2026-12-02T00:00:00Z")?;
    drop(setup);

    let (sender, receiver) = mpsc::sync_channel::<Vec<StoredSample>>(QUEUE_CAPACITY_BATCHES);
    let queue_stats = Arc::new(Mutex::new(QueueStats::default()));
    let consumer_stats = Arc::clone(&queue_stats);
    let writer_path = database.clone();
    let writer_session = session_id.clone();
    let (ready_tx, ready_rx) = mpsc::channel();

    let writer_thread = thread::spawn(move || -> Result<(u64, Vec<u64>, Vec<String>), String> {
        let mut connection = open_database(&writer_path).map_err(|error| error.to_string())?;
        ready_tx.send(()).map_err(|error| error.to_string())?;
        let mut committed_rows = 0_u64;
        let mut commit_latencies = Vec::new();

        while let Ok(batch) = receiver.recv() {
            {
                let mut stats = consumer_stats
                    .lock()
                    .map_err(|_| "queue stats mutex poisoned".to_string())?;
                stats.depth = stats.depth.saturating_sub(1);
            }

            // Optional deterministic delay simulates a slower storage writer.
            if writer_delay_ms > 0 {
                thread::sleep(Duration::from_millis(writer_delay_ms));
            }
            let started = Instant::now();
            let receipt = write_batch(&mut connection, &writer_session, &batch)
                .map_err(|error| error.to_string())?;
            committed_rows += receipt.inserted as u64;
            commit_latencies.push(started.elapsed().as_micros() as u64);
        }

        mark_completed(&connection, &writer_session).map_err(|error| error.to_string())?;
        let integrity = integrity_check(&connection).map_err(|error| error.to_string())?;
        connection
            .execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
            .map_err(|error| error.to_string())?;
        Ok((committed_rows, commit_latencies, integrity))
    });

    ready_rx.recv()?;
    let started = Instant::now();
    let mut produced_frames = 0_u64;
    while produced_frames < frames {
        let take_frames = (frames - produced_frames).min(batch_frames as u64) as usize;
        let batch = make_batch(produced_frames, take_frames);
        enqueue_with_backpressure(&sender, batch, &queue_stats)?;
        produced_frames += take_frames as u64;
    }
    drop(sender);

    let (committed_rows, mut commit_latencies, integrity) = writer_thread
        .join()
        .map_err(|_| "SQLite writer thread panicked")?
        .map_err(|error| format!("SQLite writer failed: {error}"))?;
    let elapsed = started.elapsed();

    let verification = open_database(&database)?;
    let actual_rows = count_samples(&verification, &session_id)?;
    let database_bytes = std::fs::metadata(&database)?.len();
    let stats = queue_stats
        .lock()
        .map_err(|_| "queue stats mutex poisoned")?;
    let expected_rows = frames * CHANNELS as u64;
    let batch_capacity_bytes =
        batch_frames * CHANNELS as usize * std::mem::size_of::<StoredSample>();
    let estimated_queue_payload_bytes = stats.high_water_batches * batch_capacity_bytes;

    let commit_p50 = percentile(&mut commit_latencies, 0.50);
    let commit_p95 = percentile(&mut commit_latencies, 0.95);
    let commit_p99 = percentile(&mut commit_latencies, 0.99);

    println!("SQLite bounded-queue writer benchmark (synthetic data only)");
    println!("database: {}", database.display());
    println!("frames requested: {frames}");
    println!("channels per frame: {CHANNELS}");
    println!("expected rows: {expected_rows}");
    println!("rows committed by writer: {committed_rows}");
    println!("rows read back: {actual_rows}");
    println!(
        "batch size: {batch_frames} frames ({} rows)",
        batch_frames * CHANNELS as usize
    );
    println!("queue capacity: {QUEUE_CAPACITY_BATCHES} waiting batches");
    println!(
        "outstanding high-water mark: {} batches (queued plus possibly one in-flight writer batch)",
        stats.high_water_batches
    );
    println!("artificial writer delay per batch: {writer_delay_ms} ms");
    println!("queue full retries: {}", stats.full_retries);
    println!(
        "producer backpressure wait: {:.3} ms",
        stats.backpressure_wait_ns as f64 / 1_000_000.0
    );
    println!("dropped batches/samples: 0 (blocking backpressure; no drop policy)");
    println!(
        "estimated outstanding sample-buffer payload at high-water: {estimated_queue_payload_bytes} bytes"
    );
    println!("elapsed seconds: {:.3}", elapsed.as_secs_f64());
    println!(
        "write throughput rows/s: {:.0}",
        committed_rows as f64 / elapsed.as_secs_f64()
    );
    println!("write commit latency us p50/p95/p99: {commit_p50}/{commit_p95}/{commit_p99}");
    println!("database bytes after WAL checkpoint: {database_bytes}");
    println!("integrity_check: {}", integrity.join("; "));
    println!("memory note: queue payload estimate only; process working set is not measured");

    if integrity.as_slice() != ["ok"]
        || committed_rows != expected_rows
        || actual_rows != expected_rows
    {
        return Err("bounded-queue storage verification failed".into());
    }
    Ok(())
}
