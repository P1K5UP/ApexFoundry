//! Read-only, in-memory AC2014 acquisition controller for the disposable companion prototype.
//! No telemetry payload is persisted and no simulator memory is written.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicU8, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const PHYSICS_BYTES: usize = 580;
const POLL_INTERVAL: Duration = Duration::from_millis(10);
const UDP_SERVER: &str = "127.0.0.1:9996";

const SOURCE_CONNECTING: u8 = 1;
const SOURCE_ACTIVE: u8 = 2;
const SOURCE_UNAVAILABLE: u8 = 3;
const SOURCE_ERROR: u8 = 4;

#[derive(Debug, Clone, Copy, Default)]
pub struct CaptureSnapshot {
    pub running: bool,
    pub capture_id: u64,
    pub physics_state: u8,
    pub udp_state: u8,
    pub physics_samples: u64,
    pub physics_missed_slots: u64,
    pub udp_valid_packets: u64,
    pub udp_other_packets: u64,
    pub latest_throttle: f32,
    pub latest_brake: f32,
    pub latest_gear_raw: i32,
    pub latest_rpm: i32,
    pub latest_speed_kmh: f32,
    pub latest_physics_elapsed_ns: u64,
    pub latest_udp_elapsed_ns: u64,
}

struct Metrics {
    physics_state: AtomicU8,
    udp_state: AtomicU8,
    physics_samples: AtomicU64,
    physics_missed_slots: AtomicU64,
    udp_valid_packets: AtomicU64,
    udp_other_packets: AtomicU64,
    latest_throttle: AtomicU32,
    latest_brake: AtomicU32,
    latest_gear_raw: AtomicU32,
    latest_rpm: AtomicU32,
    latest_speed_kmh: AtomicU32,
    latest_physics_elapsed_ns: AtomicU64,
    latest_udp_elapsed_ns: AtomicU64,
}

impl Metrics {
    fn new() -> Self {
        Self {
            physics_state: AtomicU8::new(SOURCE_CONNECTING),
            udp_state: AtomicU8::new(SOURCE_CONNECTING),
            physics_samples: AtomicU64::new(0),
            physics_missed_slots: AtomicU64::new(0),
            udp_valid_packets: AtomicU64::new(0),
            udp_other_packets: AtomicU64::new(0),
            latest_throttle: AtomicU32::new(0.0f32.to_bits()),
            latest_brake: AtomicU32::new(0.0f32.to_bits()),
            latest_gear_raw: AtomicU32::new(0),
            latest_rpm: AtomicU32::new(0),
            latest_speed_kmh: AtomicU32::new(0.0f32.to_bits()),
            latest_physics_elapsed_ns: AtomicU64::new(0),
            latest_udp_elapsed_ns: AtomicU64::new(0),
        }
    }

    fn snapshot(&self, running: bool, capture_id: u64) -> CaptureSnapshot {
        CaptureSnapshot {
            running,
            capture_id,
            physics_state: self.physics_state.load(Ordering::Relaxed),
            udp_state: self.udp_state.load(Ordering::Relaxed),
            physics_samples: self.physics_samples.load(Ordering::Relaxed),
            physics_missed_slots: self.physics_missed_slots.load(Ordering::Relaxed),
            udp_valid_packets: self.udp_valid_packets.load(Ordering::Relaxed),
            udp_other_packets: self.udp_other_packets.load(Ordering::Relaxed),
            latest_throttle: f32::from_bits(self.latest_throttle.load(Ordering::Relaxed)),
            latest_brake: f32::from_bits(self.latest_brake.load(Ordering::Relaxed)),
            latest_gear_raw: self.latest_gear_raw.load(Ordering::Relaxed) as i32,
            latest_rpm: self.latest_rpm.load(Ordering::Relaxed) as i32,
            latest_speed_kmh: f32::from_bits(self.latest_speed_kmh.load(Ordering::Relaxed)),
            latest_physics_elapsed_ns: self.latest_physics_elapsed_ns.load(Ordering::Relaxed),
            latest_udp_elapsed_ns: self.latest_udp_elapsed_ns.load(Ordering::Relaxed),
        }
    }
}

struct CaptureSession {
    id: u64,
    stop: Arc<AtomicBool>,
    metrics: Arc<Metrics>,
    workers: Vec<JoinHandle<()>>,
}

pub struct CaptureController {
    next_id: u64,
    session: Option<CaptureSession>,
}

impl Default for CaptureController {
    fn default() -> Self {
        Self {
            next_id: 1,
            session: None,
        }
    }
}

impl CaptureController {
    pub fn start(&mut self) -> Result<u64, &'static str> {
        if self.session.is_some() {
            return Err("capture is already active");
        }
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        let stop = Arc::new(AtomicBool::new(false));
        let capture_start = Instant::now();
        let metrics = Arc::new(Metrics::new());

        let physics = {
            let stop = Arc::clone(&stop);
            let metrics = Arc::clone(&metrics);
            thread::spawn(move || run_physics(stop, metrics, capture_start))
        };
        let udp = {
            let stop = Arc::clone(&stop);
            let metrics = Arc::clone(&metrics);
            thread::spawn(move || run_udp(stop, metrics, capture_start))
        };

        self.session = Some(CaptureSession {
            id,
            stop,
            metrics,
            workers: vec![physics, udp],
        });
        Ok(id)
    }

    pub fn snapshot(&self) -> CaptureSnapshot {
        match &self.session {
            Some(session) => session.metrics.snapshot(true, session.id),
            None => CaptureSnapshot::default(),
        }
    }

    pub fn stop(&mut self) -> bool {
        let Some(session) = self.session.take() else {
            return false;
        };
        session.stop.store(true, Ordering::Relaxed);
        for worker in session.workers {
            let _ = worker.join();
        }
        true
    }
}

impl Drop for CaptureController {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

#[cfg(windows)]
fn run_physics(stop: Arc<AtomicBool>, metrics: Arc<Metrics>, capture_start: Instant) {
    use std::ffi::c_void;
    use std::io;
    use std::ptr;

    const FILE_MAP_READ: u32 = 0x0004;
    #[link(name = "kernel32")]
    extern "system" {
        fn OpenFileMappingW(access: u32, inherit: i32, name: *const u16) -> *mut c_void;
        fn MapViewOfFile(
            mapping: *mut c_void,
            access: u32,
            offset_high: u32,
            offset_low: u32,
            bytes: usize,
        ) -> *mut c_void;
        fn UnmapViewOfFile(address: *const c_void) -> i32;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }

    struct Mapping {
        handle: *mut c_void,
        view: *const u8,
    }
    impl Mapping {
        fn open() -> io::Result<Self> {
            let name: Vec<u16> = r"Local\acpmf_physics"
                .encode_utf16()
                .chain(Some(0))
                .collect();
            let handle = unsafe { OpenFileMappingW(FILE_MAP_READ, 0, name.as_ptr()) };
            if handle.is_null() {
                return Err(io::Error::last_os_error());
            }
            let view = unsafe { MapViewOfFile(handle, FILE_MAP_READ, 0, 0, PHYSICS_BYTES) };
            if view.is_null() {
                let error = io::Error::last_os_error();
                unsafe { CloseHandle(handle) };
                return Err(error);
            }
            Ok(Self {
                handle,
                view: view.cast(),
            })
        }
        fn first_fields(&self) -> [u8; 32] {
            let mut bytes = [0u8; 32];
            unsafe { ptr::copy_nonoverlapping(self.view, bytes.as_mut_ptr(), bytes.len()) };
            bytes
        }
    }
    impl Drop for Mapping {
        fn drop(&mut self) {
            unsafe {
                UnmapViewOfFile(self.view.cast());
                CloseHandle(self.handle);
            }
        }
    }

    let mapping = loop {
        if stop.load(Ordering::Relaxed) {
            return;
        }
        match Mapping::open() {
            Ok(value) => break value,
            Err(_) => {
                metrics
                    .physics_state
                    .store(SOURCE_UNAVAILABLE, Ordering::Relaxed);
                thread::sleep(Duration::from_millis(500));
                metrics
                    .physics_state
                    .store(SOURCE_CONNECTING, Ordering::Relaxed);
            }
        }
    };
    metrics
        .physics_state
        .store(SOURCE_ACTIVE, Ordering::Relaxed);
    let mut deadline = Instant::now();
    while !stop.load(Ordering::Relaxed) {
        let bytes = mapping.first_fields();
        metrics.physics_samples.fetch_add(1, Ordering::Relaxed);
        metrics.latest_physics_elapsed_ns.store(
            capture_start.elapsed().as_nanos().min(u64::MAX as u128) as u64,
            Ordering::Relaxed,
        );
        metrics.latest_throttle.store(
            u32::from_le_bytes(bytes[4..8].try_into().unwrap()),
            Ordering::Relaxed,
        );
        metrics.latest_brake.store(
            u32::from_le_bytes(bytes[8..12].try_into().unwrap()),
            Ordering::Relaxed,
        );
        metrics.latest_gear_raw.store(
            i32::from_le_bytes(bytes[16..20].try_into().unwrap()) as u32,
            Ordering::Relaxed,
        );
        metrics.latest_rpm.store(
            i32::from_le_bytes(bytes[20..24].try_into().unwrap()) as u32,
            Ordering::Relaxed,
        );
        metrics.latest_speed_kmh.store(
            u32::from_le_bytes(bytes[28..32].try_into().unwrap()),
            Ordering::Relaxed,
        );

        deadline += POLL_INTERVAL;
        let now = Instant::now();
        if now < deadline {
            thread::sleep(deadline - now);
        } else {
            let missed = (now.duration_since(deadline).as_nanos() / POLL_INTERVAL.as_nanos() + 1)
                .min(u64::MAX as u128) as u64;
            metrics
                .physics_missed_slots
                .fetch_add(missed, Ordering::Relaxed);
            deadline += POLL_INTERVAL * missed.min(u32::MAX as u64) as u32;
        }
    }
}

#[cfg(not(windows))]
fn run_physics(_stop: Arc<AtomicBool>, metrics: Arc<Metrics>, _capture_start: Instant) {
    metrics
        .physics_state
        .store(SOURCE_UNAVAILABLE, Ordering::Relaxed);
}

#[cfg(windows)]
fn run_udp(stop: Arc<AtomicBool>, metrics: Arc<Metrics>, capture_start: Instant) {
    use std::io;
    use std::net::UdpSocket;

    let socket = match UdpSocket::bind("127.0.0.1:0") {
        Ok(value) => value,
        Err(_) => {
            metrics.udp_state.store(SOURCE_ERROR, Ordering::Relaxed);
            return;
        }
    };
    if socket
        .set_read_timeout(Some(Duration::from_millis(100)))
        .is_err()
    {
        metrics.udp_state.store(SOURCE_ERROR, Ordering::Relaxed);
        return;
    }

    let mut handshake = [0u8; 12];
    handshake[0..4].copy_from_slice(&1i32.to_le_bytes());
    handshake[4..8].copy_from_slice(&1i32.to_le_bytes());
    handshake[8..12].copy_from_slice(&0i32.to_le_bytes());
    let mut response = [0u8; 1024];
    let deadline = Instant::now() + Duration::from_secs(8);
    let mut next_send = Instant::now();
    let mut connected = false;
    while !stop.load(Ordering::Relaxed) && Instant::now() < deadline {
        if Instant::now() >= next_send {
            if socket.send_to(&handshake, UDP_SERVER).is_err() {
                metrics.udp_state.store(SOURCE_ERROR, Ordering::Relaxed);
                return;
            }
            next_send = Instant::now() + Duration::from_millis(500);
        }
        match socket.recv_from(&mut response) {
            Ok((size, _)) if size > 0 => {
                connected = true;
                break;
            }
            Ok(_) => {}
            Err(error)
                if error.kind() == io::ErrorKind::WouldBlock
                    || error.kind() == io::ErrorKind::TimedOut
                    || error.kind() == io::ErrorKind::ConnectionReset => {}
            Err(_) => {
                metrics.udp_state.store(SOURCE_ERROR, Ordering::Relaxed);
                return;
            }
        }
    }
    if stop.load(Ordering::Relaxed) {
        return;
    }
    if !connected {
        metrics
            .udp_state
            .store(SOURCE_UNAVAILABLE, Ordering::Relaxed);
        return;
    }

    let mut subscribe = [0u8; 12];
    subscribe[0..4].copy_from_slice(&1i32.to_le_bytes());
    subscribe[4..8].copy_from_slice(&1i32.to_le_bytes());
    subscribe[8..12].copy_from_slice(&1i32.to_le_bytes());
    if socket.send_to(&subscribe, UDP_SERVER).is_err() {
        metrics.udp_state.store(SOURCE_ERROR, Ordering::Relaxed);
        return;
    }
    metrics.udp_state.store(SOURCE_ACTIVE, Ordering::Relaxed);

    let mut buffer = [0u8; 2048];
    while !stop.load(Ordering::Relaxed) {
        match socket.recv_from(&mut buffer) {
            Ok((size, _)) => {
                metrics.latest_udp_elapsed_ns.store(
                    capture_start.elapsed().as_nanos().min(u64::MAX as u128) as u64,
                    Ordering::Relaxed,
                );
                if size == 328 && buffer[0] == b'a' {
                    metrics.udp_valid_packets.fetch_add(1, Ordering::Relaxed);
                } else {
                    metrics.udp_other_packets.fetch_add(1, Ordering::Relaxed);
                }
            }
            Err(error)
                if error.kind() == io::ErrorKind::WouldBlock
                    || error.kind() == io::ErrorKind::TimedOut
                    || error.kind() == io::ErrorKind::ConnectionReset => {}
            Err(_) => {
                metrics.udp_state.store(SOURCE_ERROR, Ordering::Relaxed);
                break;
            }
        }
    }

    let mut dismiss = [0u8; 12];
    dismiss[0..4].copy_from_slice(&1i32.to_le_bytes());
    dismiss[4..8].copy_from_slice(&1i32.to_le_bytes());
    dismiss[8..12].copy_from_slice(&3i32.to_le_bytes());
    let _ = socket.send_to(&dismiss, UDP_SERVER);
}

#[cfg(not(windows))]
fn run_udp(_stop: Arc<AtomicBool>, metrics: Arc<Metrics>) {
    metrics
        .udp_state
        .store(SOURCE_UNAVAILABLE, Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stopped_controller_reports_empty_snapshot() {
        let controller = CaptureController::default();
        let snapshot = controller.snapshot();
        assert!(!snapshot.running);
        assert_eq!(snapshot.capture_id, 0);
        assert_eq!(snapshot.physics_samples, 0);
    }

    #[test]
    fn capture_controller_rejects_duplicate_start() {
        let mut controller = CaptureController::default();
        assert_eq!(controller.start(), Ok(1));
        assert_eq!(controller.start(), Err("capture is already active"));
        assert!(controller.stop());
        assert!(!controller.stop());
    }

    #[test]
    fn capture_ids_advance_after_stop_and_restart() {
        let mut controller = CaptureController::default();
        assert_eq!(controller.start(), Ok(1));
        controller.stop();
        assert_eq!(controller.start(), Ok(2));
        controller.stop();
    }
}
