use apexfoundry_core_prototype::storage_spike::{
    count_samples, create_session, integrity_check, open_database, reconcile_interrupted_sessions,
    write_batch, write_batch_with_precommit_hook, StoredSample,
};
use rusqlite::Connection;
use std::env;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

fn sample(index: u64) -> StoredSample {
    let value = 100.0 + index as f64 * 0.001;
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
}

fn child_mode(path: PathBuf, session_id: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut db = open_database(path)?;
    let batch: Vec<_> = (10_000..11_000).map(sample).collect();
    write_batch_with_precommit_hook(&mut db, session_id, &batch, || {
        println!("TRANSACTION_STAGED");
        let _ = std::io::stdout().flush();
        // Parent process terminates this child while the SQLite transaction is open.
        thread::sleep(Duration::from_secs(60));
    })?;
    Ok(())
}

fn session_state(db: &Connection, session_id: &str) -> rusqlite::Result<String> {
    db.query_row(
        "SELECT state FROM sessions WHERE session_id=?1",
        [session_id],
        |row| row.get(0),
    )
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    if args.get(1).map(String::as_str) == Some("--crash-child") {
        let path = PathBuf::from(args.get(2).ok_or("missing child database path")?);
        let session = args.get(3).ok_or("missing child session ID")?;
        return child_mode(path, session);
    }

    let database = args
        .get(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("apexfoundry-crash-recovery.sqlite"));
    if database.exists() {
        return Err(format!(
            "refusing to overwrite existing database: {}",
            database.display()
        )
        .into());
    }

    let session_id = "crash-recovery-synthetic-session";
    let mut db = open_database(&database)?;
    create_session(&db, session_id, "2026-12-02T00:00:00Z")?;
    let baseline: Vec<_> = (0..100).map(sample).collect();
    write_batch(&mut db, session_id, &baseline)?;
    drop(db);

    let executable = env::current_exe()?;
    let mut child = Command::new(executable)
        .arg("--crash-child")
        .arg(&database)
        .arg(session_id)
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()?;

    let stdout = child
        .stdout
        .take()
        .ok_or("failed to capture crash child output")?;
    let mut reader = BufReader::new(stdout);
    let mut marker = String::new();
    reader.read_line(&mut marker)?;
    if marker.trim() != "TRANSACTION_STAGED" {
        let _ = child.kill();
        let _ = child.wait();
        return Err(format!(
            "child did not reach staged-transaction checkpoint; output: {marker:?}"
        )
        .into());
    }

    child.kill()?;
    let child_status = child.wait()?;
    drop(reader);

    // Reopen after forced process termination. SQLite should roll back the
    // uncommitted batch while preserving the earlier committed batch.
    let mut recovered = open_database(&database)?;
    let samples_after_crash = count_samples(&recovered, session_id)?;
    let state_before_reconciliation = session_state(&recovered, session_id)?;
    let reconciled = reconcile_interrupted_sessions(&mut recovered)?;
    let state_after_reconciliation = session_state(&recovered, session_id)?;
    let event_count: u64 = recovered.query_row(
        "SELECT COUNT(*) FROM integrity_events WHERE session_id=?1 AND event_type='startup_reconciliation'",
        [session_id],
        |row| row.get(0),
    )?;
    let integrity = integrity_check(&recovered)?;

    println!("SQLite forced-termination recovery test (synthetic data only)");
    println!("database: {}", database.display());
    println!("child terminated: {}", !child_status.success());
    println!("child reached uncommitted transaction: yes");
    println!(
        "committed baseline samples preserved: {}",
        samples_after_crash
    );
    println!(
        "uncommitted child batch absent: {}",
        samples_after_crash == 100
    );
    println!("session state before reconciliation: {state_before_reconciliation}");
    println!("sessions reconciled: {}", reconciled.len());
    println!("session state after reconciliation: {state_after_reconciliation}");
    println!("reconciliation events: {event_count}");
    println!("integrity_check: {}", integrity.join("; "));

    if child_status.success()
        || samples_after_crash != 100
        || state_before_reconciliation != "recording"
        || reconciled != vec![session_id.to_string()]
        || state_after_reconciliation != "incomplete"
        || event_count != 1
        || integrity.as_slice() != ["ok"]
    {
        return Err("crash-recovery verification failed".into());
    }
    Ok(())
}
