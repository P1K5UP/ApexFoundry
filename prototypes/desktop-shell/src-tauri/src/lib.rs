use serde::Serialize;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use tauri::{Manager, State};

#[derive(Default)]
struct CompanionManager {
    child: Option<Child>,
    pipe: Option<std::fs::File>,
    version: Option<String>,
}

#[derive(Serialize)]
struct CompanionStatus {
    state: String,
    version: Option<String>,
    process_id: Option<u32>,
    detail: String,
}

#[tauri::command]
async fn companion_start(manager: State<'_, Arc<Mutex<CompanionManager>>>) -> Result<CompanionStatus, String> {
    let manager = manager.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut manager = manager.lock().map_err(|_| "Companion manager lock poisoned".to_string())?;
        start_manager(&mut manager)
    }).await.map_err(|error| error.to_string())?
}

fn start_manager(manager: &mut CompanionManager) -> Result<CompanionStatus, String> {
    if let Some(child) = manager.child.as_mut() {
        if child.try_wait().map_err(|e| e.to_string())?.is_none() {
            return current_status(manager);
        }
        manager.child = None;
        manager.pipe = None;
        manager.version = None;
    }

    let executable = companion_executable()?;
    let child = Command::new(&executable)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Could not start companion at {}: {e}", executable.display()))?;
    let process_id = child.id();
    manager.child = Some(child);

    #[cfg(windows)]
    {
        let connection = connect_pipe(Duration::from_secs(8));
        match connection.and_then(|mut pipe| {
            let version = request_health(&mut pipe)?;
            Ok((pipe, version))
        }) {
            Ok((pipe, version)) => {
                manager.pipe = Some(pipe);
                manager.version = Some(version);
                Ok(CompanionStatus {
                    state: "ready".into(),
                    version: manager.version.clone(),
                    process_id: Some(process_id),
                    detail: "Companion started and health check passed.".into(),
                })
            }
            Err(error) => {
                if let Some(mut child) = manager.child.take() {
                    let _ = child.kill();
                    let _ = child.wait();
                }
                manager.pipe = None;
                manager.version = None;
                Err(format!("Companion started but did not become ready: {error}"))
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = process_id;
        Err("The local companion prototype currently supports Windows only.".into())
    }
}

#[tauri::command]
async fn companion_status(manager: State<'_, Arc<Mutex<CompanionManager>>>) -> Result<CompanionStatus, String> {
    let manager = manager.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut manager = manager.lock().map_err(|_| "Companion manager lock poisoned".to_string())?;
        current_status(&mut manager)
    }).await.map_err(|error| error.to_string())?
}

#[tauri::command]
async fn companion_shutdown(manager: State<'_, Arc<Mutex<CompanionManager>>>) -> Result<CompanionStatus, String> {
    let manager = manager.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut manager = manager.lock().map_err(|_| "Companion manager lock poisoned".to_string())?;
        stop_manager(&mut manager)
    }).await.map_err(|error| error.to_string())?
}

fn stop_manager(manager: &mut CompanionManager) -> Result<CompanionStatus, String> {
    let Some(mut child) = manager.child.take() else {
        manager.pipe = None;
        manager.version = None;
        return Ok(CompanionStatus {
            state: "stopped".into(), version: None, process_id: None,
            detail: "Companion was not running.".into(),
        });
    };
    let process_id = child.id();
    let mut graceful = false;
    #[cfg(windows)]
    if let Some(pipe) = manager.pipe.as_mut() {
        graceful = request_shutdown(pipe).is_ok();
    }
    manager.pipe = None;

    let deadline = Instant::now() + Duration::from_secs(3);
    let mut exited = false;
    while Instant::now() < deadline {
        if child.try_wait().map_err(|e| e.to_string())?.is_some() {
            exited = true;
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }
    if !exited {
        child.kill().map_err(|e| format!("Companion did not stop gracefully and forced termination failed: {e}"))?;
        let _ = child.wait();
    }
    manager.version = None;
    Ok(CompanionStatus {
        state: "stopped".into(), version: None, process_id: Some(process_id),
        detail: if graceful && exited {
            "Companion acknowledged shutdown and exited cleanly.".into()
        } else if exited {
            "Companion exited; graceful acknowledgement was not confirmed.".into()
        } else {
            "Companion exceeded the shutdown deadline and was terminated.".into()
        },
    })
}

fn current_status(manager: &mut CompanionManager) -> Result<CompanionStatus, String> {
    let Some(child) = manager.child.as_mut() else {
        return Ok(CompanionStatus {
            state: "stopped".into(), version: None, process_id: None,
            detail: "Companion is not running.".into(),
        });
    };
    if let Some(exit) = child.try_wait().map_err(|e| e.to_string())? {
        let detail = format!("Companion exited unexpectedly (status: {exit}).");
        manager.child = None;
        manager.pipe = None;
        manager.version = None;
        return Ok(CompanionStatus {
            state: "failed".into(), version: None, process_id: None, detail,
        });
    }
    #[cfg(windows)]
    {
        if let Some(pipe) = manager.pipe.as_mut() {
            match request_health(pipe) {
                Ok(version) => {
                    manager.version = Some(version.clone());
                    return Ok(CompanionStatus {
                        state: "ready".into(), version: Some(version),
                        process_id: manager.child.as_ref().map(Child::id),
                        detail: "Companion process and IPC health check are responding.".into(),
                    });
                }
                Err(error) => {
                    return Ok(CompanionStatus {
                        state: "unresponsive".into(), version: manager.version.clone(),
                        process_id: manager.child.as_ref().map(Child::id),
                        detail: format!("Process is running but IPC health check failed: {error}"),
                    });
                }
            }
        }
    }
    Ok(CompanionStatus {
        state: "running".into(), version: manager.version.clone(),
        process_id: manager.child.as_ref().map(Child::id),
        detail: "Process is running; IPC is not connected.".into(),
    })
}

fn companion_executable() -> Result<PathBuf, String> {
    if let Some(override_path) = std::env::var_os("APEXFOUNDRY_COMPANION_EXE") {
        let path = PathBuf::from(override_path);
        if path.is_file() { return Ok(path); }
        return Err(format!("APEXFOUNDRY_COMPANION_EXE does not point to a file: {}", path.display()));
    }
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let candidates = [
        manifest.join("../../rust-core/target/release/companion-service.exe"),
        manifest.join("../../rust-core/target/debug/companion-service.exe"),
    ];
    candidates.into_iter().find(|path| path.is_file()).ok_or_else(|| {
        "Companion executable not found. Build it with cargo build --release --locked --bin companion-service, or set APEXFOUNDRY_COMPANION_EXE.".into()
    })
}

#[cfg(windows)]
const PIPE_NAME: &str = r"\\.\pipe\ApexFoundry.Companion.v1";

#[cfg(windows)]
fn connect_pipe(timeout: Duration) -> std::io::Result<std::fs::File> {
    use std::ffi::c_void;
    use std::os::windows::io::FromRawHandle;
    use std::ptr;
    use std::time::Instant;
    const GENERIC_READ: u32 = 0x80000000;
    const GENERIC_WRITE: u32 = 0x40000000;
    const OPEN_EXISTING: u32 = 3;
    const INVALID_HANDLE_VALUE: *mut c_void = -1isize as *mut c_void;
    #[link(name = "kernel32")]
    extern "system" {
        fn WaitNamedPipeW(name: *const u16, timeout_ms: u32) -> i32;
        fn CreateFileW(name: *const u16, desired_access: u32, share_mode: u32,
            security_attributes: *mut c_void, creation_disposition: u32,
            flags_and_attributes: u32, template_file: *mut c_void) -> *mut c_void;
    }
    let name: Vec<u16> = PIPE_NAME.encode_utf16().chain(std::iter::once(0)).collect();
    let deadline = Instant::now() + timeout;
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(std::io::Error::new(std::io::ErrorKind::TimedOut, "timed out waiting for companion pipe"));
        }
        let wait_ms = remaining.as_millis().min(500) as u32;
        if unsafe { WaitNamedPipeW(name.as_ptr(), wait_ms.max(1)) } != 0 {
            let handle = unsafe { CreateFileW(name.as_ptr(), GENERIC_READ | GENERIC_WRITE, 0,
                ptr::null_mut(), OPEN_EXISTING, 0, ptr::null_mut()) };
            if handle != INVALID_HANDLE_VALUE {
                // SAFETY: CreateFileW returned a valid handle and ownership transfers to File.
                return Ok(unsafe { std::fs::File::from_raw_handle(handle) });
            }
            let error = std::io::Error::last_os_error();
            if error.raw_os_error() != Some(231) { return Err(error); } // ERROR_PIPE_BUSY
        } else {
            thread::sleep(Duration::from_millis(50));
        }
    }
}

#[cfg(windows)]
fn exchange(pipe: &mut std::fs::File, request: apexfoundry_core_prototype::companion_protocol::Frame,
    expected: apexfoundry_core_prototype::companion_protocol::MessageType)
    -> std::io::Result<apexfoundry_core_prototype::companion_protocol::Frame>
{
    use std::io::{Read, Write};
    use apexfoundry_core_prototype::companion_protocol::{Frame, FRAME_PREFIX_BYTES, MAX_FRAME_PAYLOAD, MIN_FRAME_PAYLOAD};
    let encoded = request.encode().map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, format!("{e:?}")))?;
    pipe.write_all(&encoded)?;
    pipe.flush()?;
    let mut prefix = [0u8; FRAME_PREFIX_BYTES];
    pipe.read_exact(&mut prefix)?;
    let length = u32::from_le_bytes(prefix) as usize;
    if !(MIN_FRAME_PAYLOAD..=MAX_FRAME_PAYLOAD).contains(&length) {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "invalid response frame length"));
    }
    let mut bytes = Vec::with_capacity(FRAME_PREFIX_BYTES + length);
    bytes.extend_from_slice(&prefix);
    bytes.resize(FRAME_PREFIX_BYTES + length, 0);
    pipe.read_exact(&mut bytes[FRAME_PREFIX_BYTES..])?;
    let response = Frame::decode(&bytes).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, format!("{e:?}")))?;
    if response.message_type != expected || response.request_id != request.request_id {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "response type or request ID mismatch"));
    }
    Ok(response)
}

#[cfg(windows)]
fn request_health(pipe: &mut std::fs::File) -> std::io::Result<String> {
    use apexfoundry_core_prototype::companion_protocol::{Frame, MessageType};
    let response = exchange(pipe, Frame::new(MessageType::HealthRequest, 101, vec![])
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidInput, format!("{e:?}")))?,
        MessageType::HealthResponse)?;
    if response.body.len() < 3 || response.body[0] != 1 {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "companion did not report READY"));
    }
    let length = u16::from_le_bytes([response.body[1], response.body[2]]) as usize;
    if response.body.len() != 3 + length {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "invalid health response body"));
    }
    String::from_utf8(response.body[3..].to_vec())
        .map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidData, "invalid companion version"))
}

#[cfg(windows)]
fn request_shutdown(pipe: &mut std::fs::File) -> std::io::Result<()> {
    use apexfoundry_core_prototype::companion_protocol::{Frame, MessageType};
    let response = exchange(pipe, Frame::new(MessageType::ShutdownRequest, 102, vec![])
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidInput, format!("{e:?}")))?,
        MessageType::ShutdownResponse)?;
    if !response.body.is_empty() {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "shutdown acknowledgement body must be empty"));
    }
    Ok(())
}

pub fn run() {
    let app = tauri::Builder::default()
        .manage(Arc::new(Mutex::new(CompanionManager::default())))
        .invoke_handler(tauri::generate_handler![companion_start, companion_status, companion_shutdown])
        .build(tauri::generate_context!())
        .expect("error while building ApexFoundry");
    app.run(|app_handle, event| {
        if matches!(event, tauri::RunEvent::Exit) {
            let state = app_handle.state::<Arc<Mutex<CompanionManager>>>();
            if let Ok(mut manager) = state.lock() {
                let _ = stop_manager(&mut manager);
            };
        }
    });
}
