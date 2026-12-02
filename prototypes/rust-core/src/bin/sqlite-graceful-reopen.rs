use apexfoundry_core_prototype::storage_spike::{
    count_samples, create_session, integrity_check, mark_completed, open_database, write_batch,
    StoredSample,
};
use rusqlite::Connection;
use std::env;
use std::path::PathBuf;

fn session_state(db: &Connection, session_id: &str) -> rusqlite::Result<String> {
    db.query_row(
        "SELECT state FROM sessions WHERE session_id=?1",
        [session_id],
        |row| row.get(0),
    )
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let database = env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("apexfoundry-graceful-reopen.sqlite"));
    if database.exists() {
        return Err(format!(
            "refusing to overwrite existing database: {}",
            database.display()
        )
        .into());
    }

    let session_id = "graceful-reopen-synthetic-session";
    let mut db = open_database(&database)?;
    create_session(&db, session_id, "2026-12-02T00:00:00Z")?;

    let samples: Vec<_> = (0..10_000u64)
        .map(|index| {
            let value = 80.0 + index as f64 * 0.002;
            StoredSample {
                monotonic_ns: index * 8_000_000,
                source_id: 1,
                source_field_id: 1,
                source_sequence: Some(index),
                raw_value: value,
                normalized_value: Some(value),
                unit_code: 2,
                quality_flags: 0,
            }
        })
        .collect();

    write_batch(&mut db, session_id, &samples)?;
    let completed = mark_completed(&db, session_id)?;
    let state_before_close = session_state(&db, session_id)?;
    let count_before_close = count_samples(&db, session_id)?;
    drop(db); // Explicit graceful connection close.

    let reopened = open_database(&database)?;
    let state_after_reopen = session_state(&reopened, session_id)?;
    let count_after_reopen = count_samples(&reopened, session_id)?;
    let integrity = integrity_check(&reopened)?;

    println!("SQLite graceful close/reopen test (synthetic data only)");
    println!("database: {}", database.display());
    println!("mark_completed changed session: {completed}");
    println!("session state before close: {state_before_close}");
    println!("samples before close: {count_before_close}");
    println!("session state after reopen: {state_after_reopen}");
    println!("samples after reopen: {count_after_reopen}");
    println!("integrity_check: {}", integrity.join("; "));

    if !completed
        || state_before_close != "complete"
        || state_after_reopen != "complete"
        || count_before_close != 10_000
        || count_after_reopen != 10_000
        || integrity.as_slice() != ["ok"]
    {
        return Err("graceful close/reopen verification failed".into());
    }
    Ok(())
}
