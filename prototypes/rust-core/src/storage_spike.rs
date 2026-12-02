//! Disposable native-only SQLite storage experiment for M1.
//! This is deliberately separate from the product data model and API.

use rusqlite::{params, Connection, OpenFlags, OptionalExtension, TransactionBehavior};
use std::path::Path;
use std::time::Duration;

pub const STORAGE_SCHEMA_VERSION: i64 = 1;

#[derive(Debug, Clone, Copy)]
pub struct StoredSample {
    pub monotonic_ns: u64,
    pub source_id: u32,
    pub source_field_id: u32,
    pub source_sequence: Option<u64>,
    pub raw_value: f64,
    pub normalized_value: Option<f64>,
    pub unit_code: u32,
    pub quality_flags: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BatchReceipt {
    pub batch_id: i64,
    pub inserted: usize,
    pub first_monotonic_ns: u64,
    pub last_monotonic_ns: u64,
}

pub fn open_database(path: impl AsRef<Path>) -> rusqlite::Result<Connection> {
    let connection = Connection::open(path)?;
    configure(&connection)?;
    migrate(&connection)?;
    Ok(connection)
}

pub fn open_reader(path: impl AsRef<Path>) -> rusqlite::Result<Connection> {
    let connection = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    connection.busy_timeout(Duration::from_secs(5))?;
    connection.pragma_update(None, "query_only", true)?;
    Ok(connection)
}

fn configure(connection: &Connection) -> rusqlite::Result<()> {
    connection.busy_timeout(Duration::from_secs(5))?;
    connection.pragma_update(None, "foreign_keys", true)?;
    connection.pragma_update(None, "journal_mode", "WAL")?;
    connection.pragma_update(None, "synchronous", "FULL")?;
    connection.pragma_update(None, "wal_autocheckpoint", 1000_i64)?;
    Ok(())
}

fn migrate(connection: &Connection) -> rusqlite::Result<()> {
    let current: i64 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if current > STORAGE_SCHEMA_VERSION {
        return Err(rusqlite::Error::InvalidQuery);
    }
    if current == 0 {
        let tx = connection.unchecked_transaction()?;
        tx.execute_batch(
            "CREATE TABLE sessions (
                session_id TEXT PRIMARY KEY NOT NULL,
                schema_version INTEGER NOT NULL,
                started_utc TEXT NOT NULL,
                state TEXT NOT NULL CHECK(state IN ('recording','complete','incomplete'))
             );
             CREATE TABLE sample_batches (
                batch_id INTEGER PRIMARY KEY,
                session_id TEXT NOT NULL REFERENCES sessions(session_id),
                first_monotonic_ns INTEGER NOT NULL,
                last_monotonic_ns INTEGER NOT NULL,
                sample_count INTEGER NOT NULL CHECK(sample_count > 0),
                committed_utc TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
             );
             CREATE TABLE samples (
                sample_id INTEGER PRIMARY KEY,
                batch_id INTEGER NOT NULL REFERENCES sample_batches(batch_id) ON DELETE CASCADE,
                monotonic_ns INTEGER NOT NULL,
                source_id INTEGER NOT NULL,
                source_field_id INTEGER NOT NULL,
                source_sequence INTEGER,
                raw_value_bits INTEGER NOT NULL,
                normalized_value REAL,
                unit_code INTEGER NOT NULL,
                quality_flags INTEGER NOT NULL
             );
             CREATE INDEX idx_samples_time ON samples(monotonic_ns, sample_id);
             CREATE INDEX idx_samples_batch ON samples(batch_id, sample_id);
             CREATE TABLE integrity_events (
                event_id INTEGER PRIMARY KEY,
                session_id TEXT NOT NULL REFERENCES sessions(session_id),
                event_type TEXT NOT NULL,
                detail TEXT NOT NULL,
                created_utc TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
             );
             PRAGMA user_version = 1;",
        )?;
        tx.commit()?;
    }
    Ok(())
}

pub fn create_session(
    connection: &Connection,
    session_id: &str,
    started_utc: &str,
) -> rusqlite::Result<()> {
    connection.execute(
        "INSERT INTO sessions(session_id, schema_version, started_utc, state)
         VALUES (?1, ?2, ?3, 'recording')",
        params![session_id, STORAGE_SCHEMA_VERSION, started_utc],
    )?;
    Ok(())
}

pub fn mark_session_incomplete(connection: &Connection, session_id: &str) -> rusqlite::Result<bool> {
    let changed = connection.execute(
        "UPDATE sessions SET state='incomplete' WHERE session_id=?1 AND state='recording'",
        [session_id],
    )?;
    Ok(changed == 1)
}

/// Mark sessions left in the recording state by an interrupted process as incomplete.
/// Call once during single-writer startup, after opening the database.
pub fn reconcile_interrupted_sessions(connection: &mut Connection) -> rusqlite::Result<Vec<String>> {
    let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let session_ids = {
        let mut statement = tx.prepare(
            "SELECT session_id FROM sessions WHERE state='recording' ORDER BY started_utc, session_id"
        )?;
        let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
        rows.collect::<rusqlite::Result<Vec<_>>>()?
    };
    for session_id in &session_ids {
        tx.execute(
            "UPDATE sessions SET state='incomplete' WHERE session_id=?1 AND state='recording'",
            [session_id],
        )?;
        tx.execute(
            "INSERT INTO integrity_events(session_id, event_type, detail)
             VALUES (?1, 'startup_reconciliation', 'Session was still recording when the database was reopened')",
            [session_id],
        )?;
    }
    tx.commit()?;
    Ok(session_ids)
}

pub fn write_batch(
    connection: &mut Connection,
    session_id: &str,
    samples: &[StoredSample],
) -> rusqlite::Result<BatchReceipt> {
    write_batch_with_precommit_hook(connection, session_id, samples, || {})
}

/// Crash-test seam: invokes before_commit after rows are staged but before commit.
/// Production callers should use write_batch.
pub fn write_batch_with_precommit_hook<F>(
    connection: &mut Connection,
    session_id: &str,
    samples: &[StoredSample],
    before_commit: F,
) -> rusqlite::Result<BatchReceipt>
where
    F: FnOnce(),
{
    if samples.is_empty() {
        return Err(rusqlite::Error::InvalidParameterName("empty batch".into()));
    }
    let first = samples.first().unwrap().monotonic_ns;
    let last = samples.last().unwrap().monotonic_ns;
    if samples.windows(2).any(|pair| pair[0].monotonic_ns > pair[1].monotonic_ns) {
        return Err(rusqlite::Error::InvalidParameterName("batch timestamps not ordered".into()));
    }

    let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let exists: Option<String> = tx.query_row(
        "SELECT session_id FROM sessions WHERE session_id=?1",
        [session_id],
        |row| row.get(0),
    ).optional()?;
    if exists.is_none() {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    }
    tx.execute(
        "INSERT INTO sample_batches(session_id, first_monotonic_ns, last_monotonic_ns, sample_count)
         VALUES (?1, ?2, ?3, ?4)",
        params![session_id, first as i64, last as i64, samples.len() as i64],
    )?;
    let batch_id = tx.last_insert_rowid();
    {
        let mut statement = tx.prepare_cached(
            "INSERT INTO samples(batch_id, monotonic_ns, source_id, source_field_id,
                source_sequence, raw_value_bits, normalized_value, unit_code, quality_flags)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        )?;
        for sample in samples {
            statement.execute(params![
                batch_id,
                sample.monotonic_ns as i64,
                sample.source_id,
                sample.source_field_id,
                sample.source_sequence.map(|v| v as i64),
                sample.raw_value.to_bits() as i64,
                sample.normalized_value,
                sample.unit_code,
                sample.quality_flags,
            ])?;
        }
    }
    before_commit();
    tx.commit()?;
    Ok(BatchReceipt {
        batch_id,
        inserted: samples.len(),
        first_monotonic_ns: first,
        last_monotonic_ns: last,
    })
}

pub fn count_samples(connection: &Connection, session_id: &str) -> rusqlite::Result<u64> {
    connection.query_row(
        "SELECT COUNT(*) FROM samples s
         JOIN sample_batches b ON b.batch_id=s.batch_id
         WHERE b.session_id=?1",
        [session_id],
        |row| row.get(0),
    )
}

pub fn read_time_range(
    connection: &Connection,
    session_id: &str,
    from_ns: u64,
    to_ns: u64,
    limit: usize,
) -> rusqlite::Result<Vec<(u64, f64, Option<f64>, u32)>> {
    let mut statement = connection.prepare(
        "SELECT s.monotonic_ns, s.raw_value_bits, s.normalized_value, s.quality_flags
         FROM samples s JOIN sample_batches b ON b.batch_id=s.batch_id
         WHERE b.session_id=?1 AND s.monotonic_ns>=?2 AND s.monotonic_ns<=?3
         ORDER BY s.monotonic_ns, s.sample_id LIMIT ?4",
    )?;
    let rows = statement.query_map(
        params![session_id, from_ns as i64, to_ns as i64, limit as i64],
        |row| {
            let time: i64 = row.get(0)?;
            let raw_bits: i64 = row.get(1)?;
            let normalized: Option<f64> = row.get(2)?;
            let flags: u32 = row.get(3)?;
            Ok((time as u64, f64::from_bits(raw_bits as u64), normalized, flags))
        },
    )?;
    rows.collect()
}

pub fn integrity_check(connection: &Connection) -> rusqlite::Result<Vec<String>> {
    let mut statement = connection.prepare("PRAGMA integrity_check")?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
    rows.collect()
}

pub fn mark_completed(connection: &Connection, session_id: &str) -> rusqlite::Result<bool> {
    let changed = connection.execute(
        "UPDATE sessions SET state='complete' WHERE session_id=?1 AND state='recording'",
        [session_id],
    )?;
    Ok(changed == 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(index: u64) -> StoredSample {
        let value = 80.0 + index as f64 * 0.01;
        StoredSample {
            monotonic_ns: index * 8_000_000,
            source_id: 1,
            source_field_id: 2,
            source_sequence: Some(index),
            raw_value: value,
            normalized_value: Some(value),
            unit_code: 2,
            quality_flags: if index % 17 == 0 { 1 << 5 } else { 0 },
        }
    }

    #[test]
    fn migrates_creates_session_and_writes_atomic_batch() {
        let mut db = open_database(":memory:").unwrap();
        create_session(&db, "synthetic-1", "2026-12-02T00:00:00Z").unwrap();
        let batch: Vec<_> = (0..100).map(sample).collect();
        let receipt = write_batch(&mut db, "synthetic-1", &batch).unwrap();
        assert_eq!(receipt.inserted, 100);
        assert_eq!(count_samples(&db, "synthetic-1").unwrap(), 100);
        assert_eq!(integrity_check(&db).unwrap(), vec!["ok"]);
    }

    #[test]
    fn rejects_empty_or_unordered_batches_without_partial_rows() {
        let mut db = open_database(":memory:").unwrap();
        create_session(&db, "s", "now").unwrap();
        assert!(write_batch(&mut db, "s", &[]).is_err());
        let unordered = [sample(2), sample(1)];
        assert!(write_batch(&mut db, "s", &unordered).is_err());
        assert_eq!(count_samples(&db, "s").unwrap(), 0);
    }

    #[test]
    fn preserves_raw_float_bits_and_quality_flags() {
        let mut db = open_database(":memory:").unwrap();
        create_session(&db, "s", "now").unwrap();
        let mut original = sample(3);
        original.raw_value = -0.0;
        original.normalized_value = None;
        original.quality_flags = 0xA5;
        write_batch(&mut db, "s", &[original]).unwrap();
        let rows = read_time_range(&db, "s", 0, 100_000_000, 10).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].1.to_bits(), (-0.0_f64).to_bits());
        assert_eq!(rows[0].2, None);
        assert_eq!(rows[0].3, 0xA5);
    }

    #[test]
    fn incomplete_state_is_explicit_and_idempotent() {
        let db = open_database(":memory:").unwrap();
        create_session(&db, "s", "now").unwrap();
        assert!(mark_session_incomplete(&db, "s").unwrap());
        assert!(!mark_session_incomplete(&db, "s").unwrap());
    }
}
