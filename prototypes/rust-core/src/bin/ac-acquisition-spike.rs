#[cfg(not(windows))]
fn main() {
    eprintln!("The AC acquisition spike is Windows-only.");
}

#[cfg(windows)]
mod windows_impl {
    //! Disposable, read-only Assetto Corsa 2014 acquisition spike.
    //! Windows only. Reads a small physics snapshot and counts UDP RTCarInfo packets.
    //! No simulator memory is written and no telemetry payload is persisted.

    use std::ffi::c_void;
    use std::io;
    use std::net::UdpSocket;
    use std::ptr;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::sync::mpsc::{self, SyncSender, TrySendError};
    use std::sync::Arc;
    use std::thread;
    use std::time::{Duration, Instant};

    const FILE_MAP_READ: u32 = 0x0004;
    const PHYSICS_BYTES: usize = 580;
    const UDP_SERVER: &str = "127.0.0.1:9996";
    const QUEUE_CAPACITY: usize = 8192;
    const POLL_INTERVAL: Duration = Duration::from_millis(10);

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

    struct ReadOnlyMapping {
        handle: *mut c_void,
        view: *const u8,
    }

    impl ReadOnlyMapping {
        fn open(name: &str, bytes: usize) -> io::Result<Self> {
            let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
            // SAFETY: wide is NUL-terminated and remains alive for this call.
            let handle = unsafe { OpenFileMappingW(FILE_MAP_READ, 0, wide.as_ptr()) };
            if handle.is_null() {
                return Err(io::Error::last_os_error());
            }
            // SAFETY: handle is a valid mapping handle returned above.
            let view = unsafe { MapViewOfFile(handle, FILE_MAP_READ, 0, 0, bytes) };
            if view.is_null() {
                let error = io::Error::last_os_error();
                // SAFETY: handle was successfully opened above.
                unsafe { CloseHandle(handle) };
                return Err(error);
            }
            Ok(Self {
                handle,
                view: view.cast(),
            })
        }

        fn physics_snapshot(&self) -> [u8; 32] {
            let mut bytes = [0u8; 32];
            // SAFETY: the view covers at least 580 bytes; this copies only its first
            // 32 bytes. AC may update concurrently, so this is not an atomic snapshot.
            unsafe { ptr::copy_nonoverlapping(self.view, bytes.as_mut_ptr(), bytes.len()) };
            bytes
        }
    }

    impl Drop for ReadOnlyMapping {
        fn drop(&mut self) {
            // SAFETY: resources were created by the matching Win32 calls.
            unsafe {
                UnmapViewOfFile(self.view.cast());
                CloseHandle(self.handle);
            }
        }
    }

    #[derive(Debug)]
    enum Event {
        Physics {
            ns: u128,
            packet_id: i32,
            throttle: f32,
            brake: f32,
            gear_raw: i32,
            rpm: i32,
            speed_kmh: f32,
        },
        Udp {
            ns: u128,
            valid_rtcarinfo: bool,
        },
        Status(String),
    }

    fn enqueue(tx: &SyncSender<Event>, event: Event, overflows: &AtomicU64) {
        if let Err(TrySendError::Full(_)) = tx.try_send(event) {
            overflows.fetch_add(1, Ordering::Relaxed);
        }
    }

    fn run_shared_memory(
        tx: SyncSender<Event>,
        stop: Arc<AtomicBool>,
        start: Instant,
        overflows: Arc<AtomicU64>,
        missed_slots: Arc<AtomicU64>,
    ) {
        let mapping = match ReadOnlyMapping::open(r"Local\acpmf_physics", PHYSICS_BYTES) {
            Ok(value) => value,
            Err(error) => {
                enqueue(
                    &tx,
                    Event::Status(format!("Shared memory unavailable: {error}")),
                    &overflows,
                );
                return;
            }
        };
        enqueue(
            &tx,
            Event::Status("Read-only physics mapping opened.".to_string()),
            &overflows,
        );

        let mut deadline = Instant::now();
        while !stop.load(Ordering::Relaxed) {
            let bytes = mapping.physics_snapshot();
            enqueue(
                &tx,
                Event::Physics {
                    ns: start.elapsed().as_nanos(),
                    packet_id: i32::from_le_bytes(bytes[0..4].try_into().unwrap()),
                    throttle: f32::from_le_bytes(bytes[4..8].try_into().unwrap()),
                    brake: f32::from_le_bytes(bytes[8..12].try_into().unwrap()),
                    gear_raw: i32::from_le_bytes(bytes[16..20].try_into().unwrap()),
                    rpm: i32::from_le_bytes(bytes[20..24].try_into().unwrap()),
                    speed_kmh: f32::from_le_bytes(bytes[28..32].try_into().unwrap()),
                },
                &overflows,
            );

            deadline += POLL_INTERVAL;
            let now = Instant::now();
            if now < deadline {
                thread::sleep(deadline - now);
            } else {
                let late = now.duration_since(deadline).as_nanos();
                let skipped = (late / POLL_INTERVAL.as_nanos() + 1).min(u64::MAX as u128) as u64;
                missed_slots.fetch_add(skipped, Ordering::Relaxed);
                deadline += POLL_INTERVAL * skipped.min(u32::MAX as u64) as u32;
            }
        }
    }

    fn handshake(socket: &UdpSocket) -> io::Result<()> {
        let mut request = [0u8; 12];
        request[0..4].copy_from_slice(&1i32.to_le_bytes());
        request[4..8].copy_from_slice(&1i32.to_le_bytes());
        request[8..12].copy_from_slice(&0i32.to_le_bytes());
        let mut response = [0u8; 1024];
        let deadline = Instant::now() + Duration::from_secs(8);
        let mut next_send = Instant::now();

        while Instant::now() < deadline {
            if Instant::now() >= next_send {
                socket.send_to(&request, UDP_SERVER)?;
                next_send = Instant::now() + Duration::from_millis(500);
            }
            match socket.recv_from(&mut response) {
                Ok((size, _)) if size > 0 => return Ok(()),
                Ok(_) => {}
                Err(error)
                    if error.kind() == io::ErrorKind::WouldBlock
                        || error.kind() == io::ErrorKind::TimedOut
                        || error.kind() == io::ErrorKind::ConnectionReset => {}
                Err(error) => return Err(error),
            }
        }
        Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "AC UDP handshake timed out; confirm AC2014 is in an active session",
        ))
    }

    fn run_udp(
        tx: SyncSender<Event>,
        stop: Arc<AtomicBool>,
        start: Instant,
        overflows: Arc<AtomicU64>,
    ) {
        let socket = match UdpSocket::bind("127.0.0.1:0") {
            Ok(value) => value,
            Err(error) => {
                enqueue(
                    &tx,
                    Event::Status(format!("UDP bind failed: {error}")),
                    &overflows,
                );
                return;
            }
        };
        if let Err(error) = socket.set_read_timeout(Some(Duration::from_millis(100))) {
            enqueue(
                &tx,
                Event::Status(format!("UDP timeout configuration failed: {error}")),
                &overflows,
            );
            return;
        }
        if let Err(error) = handshake(&socket) {
            enqueue(
                &tx,
                Event::Status(format!("UDP unavailable: {error}")),
                &overflows,
            );
            return;
        }

        let mut subscribe = [0u8; 12];
        subscribe[0..4].copy_from_slice(&1i32.to_le_bytes());
        subscribe[4..8].copy_from_slice(&1i32.to_le_bytes());
        subscribe[8..12].copy_from_slice(&1i32.to_le_bytes());
        if let Err(error) = socket.send_to(&subscribe, UDP_SERVER) {
            enqueue(
                &tx,
                Event::Status(format!("UDP subscribe failed: {error}")),
                &overflows,
            );
            return;
        }
        enqueue(
            &tx,
            Event::Status("UDP handshake succeeded; subscribed to updates.".to_string()),
            &overflows,
        );

        let mut buffer = [0u8; 2048];
        while !stop.load(Ordering::Relaxed) {
            match socket.recv_from(&mut buffer) {
                Ok((size, _)) => {
                    let valid = size == 328 && buffer[0] == b'a';
                    enqueue(
                        &tx,
                        Event::Udp {
                            ns: start.elapsed().as_nanos(),
                            valid_rtcarinfo: valid,
                        },
                        &overflows,
                    );
                }
                Err(error)
                    if error.kind() == io::ErrorKind::WouldBlock
                        || error.kind() == io::ErrorKind::TimedOut
                        || error.kind() == io::ErrorKind::ConnectionReset =>
                {
                    // Windows may surface an ICMP port-unreachable response as
                    // WSAECONNRESET while AC is not listening. Keep the receiver
                    // alive until the capture deadline; this is not a valid packet.
                }
                Err(error) => {
                    enqueue(
                        &tx,
                        Event::Status(format!("UDP receive error: {error}")),
                        &overflows,
                    );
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

    pub fn run() {
        let seconds = std::env::args()
            .nth(1)
            .and_then(|v| v.parse::<u64>().ok())
            .filter(|v| (5..=300).contains(v))
            .unwrap_or(30);
        println!("ApexFoundry read-only AC2014 Rust acquisition spike");
        println!("Capture: {seconds}s | shared-memory target: 100 Hz | UDP: localhost:9996");
        println!("No payloads are saved; no simulator memory is written.");

        let start = Instant::now();
        let stop = Arc::new(AtomicBool::new(false));
        let overflows = Arc::new(AtomicU64::new(0));
        let missed_slots = Arc::new(AtomicU64::new(0));
        let (tx, rx) = mpsc::sync_channel::<Event>(QUEUE_CAPACITY);

        let shared_thread = {
            let tx = tx.clone();
            let stop = Arc::clone(&stop);
            let overflows = Arc::clone(&overflows);
            let missed_slots = Arc::clone(&missed_slots);
            thread::spawn(move || run_shared_memory(tx, stop, start, overflows, missed_slots))
        };
        let udp_thread = {
            let tx = tx.clone();
            let stop = Arc::clone(&stop);
            let overflows = Arc::clone(&overflows);
            thread::spawn(move || run_udp(tx, stop, start, overflows))
        };
        drop(tx);

        let capture_end = start + Duration::from_secs(seconds);
        let mut physics_count = 0u64;
        let mut physics_distinct = 0u64;
        let mut physics_non_increasing = 0u64;
        let mut previous_packet: Option<i32> = None;
        let mut first_physics_ns: Option<u128> = None;
        let mut last_physics_ns: Option<u128> = None;
        let mut udp_count = 0u64;
        let mut udp_valid = 0u64;
        let mut udp_other = 0u64;
        let mut previous_udp_ns: Option<u128> = None;
        let mut udp_interval_sum_ns = 0u128;
        let mut udp_interval_count = 0u64;
        let mut udp_max_gap_ns = 0u128;
        let mut latest_fields = (0.0f32, 0.0f32, 0i32, 0i32, 0.0f32);
        let mut status_messages = Vec::new();

        while Instant::now() < capture_end {
            match rx.recv_timeout(Duration::from_millis(100)) {
                Ok(Event::Physics {
                    ns,
                    packet_id,
                    throttle,
                    brake,
                    gear_raw,
                    rpm,
                    speed_kmh,
                }) => {
                    physics_count += 1;
                    if first_physics_ns.is_none() {
                        first_physics_ns = Some(ns);
                    }
                    last_physics_ns = Some(ns);
                    if let Some(previous) = previous_packet {
                        if packet_id > previous {
                            physics_distinct += 1;
                        } else {
                            physics_non_increasing += 1;
                        }
                    } else {
                        physics_distinct = 1;
                    }
                    previous_packet = Some(packet_id);
                    latest_fields = (throttle, brake, gear_raw, rpm, speed_kmh);
                }
                Ok(Event::Udp {
                    ns,
                    valid_rtcarinfo,
                }) => {
                    udp_count += 1;
                    if valid_rtcarinfo {
                        udp_valid += 1;
                    } else {
                        udp_other += 1;
                    }
                    if let Some(previous) = previous_udp_ns {
                        let gap = ns.saturating_sub(previous);
                        udp_interval_sum_ns += gap;
                        udp_interval_count += 1;
                        udp_max_gap_ns = udp_max_gap_ns.max(gap);
                    }
                    previous_udp_ns = Some(ns);
                }
                Ok(Event::Status(message)) => status_messages.push(message),
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    // Keep the requested capture window even if both acquisition
                    // workers have exited, so elapsed time and failure state are honest.
                    thread::sleep(Duration::from_millis(100));
                }
            }
        }

        stop.store(true, Ordering::Relaxed);
        let _ = shared_thread.join();
        let _ = udp_thread.join();

        let elapsed = start.elapsed().as_secs_f64();
        let mean_udp_ms = if udp_interval_count > 0 {
            udp_interval_sum_ns as f64 / udp_interval_count as f64 / 1_000_000.0
        } else {
            0.0
        };
        let max_udp_ms = udp_max_gap_ns as f64 / 1_000_000.0;
        let physics_span = match (first_physics_ns, last_physics_ns) {
            (Some(first), Some(last)) if last > first => (last - first) as f64 / 1_000_000_000.0,
            _ => 0.0,
        };

        println!("\n[STATUS]");
        for message in status_messages {
            println!("- {message}");
        }
        println!("\n[SHARED MEMORY]");
        println!("Samples: {physics_count}; distinct increasing packet IDs: {physics_distinct}; non-increasing: {physics_non_increasing}");
        println!(
            "Observed sample span: {physics_span:.3}s; average observed rate: {:.1} samples/s",
            if physics_span > 0.0 {
                (physics_count.saturating_sub(1)) as f64 / physics_span
            } else {
                0.0
            }
        );
        println!(
            "Missed 100 Hz schedule slots: {}",
            missed_slots.load(Ordering::Relaxed)
        );
        println!(
            "Latest snapshot: throttle={:.3}, brake={:.3}, gearRaw={}, rpm={}, speedKmh={:.2}",
            latest_fields.0, latest_fields.1, latest_fields.2, latest_fields.3, latest_fields.4
        );
        println!("\n[UDP]");
        println!("Packets: {udp_count}; valid RTCarInfo (328B, 'a'): {udp_valid}; other/malformed: {udp_other}");
        println!(
            "Mean receive interval: {mean_udp_ms:.3}ms; maximum observed gap: {max_udp_ms:.3}ms"
        );
        println!("\n[PIPELINE]");
        println!(
            "Bounded event queue capacity: {QUEUE_CAPACITY}; enqueue overflows: {}",
            overflows.load(Ordering::Relaxed)
        );
        println!("Elapsed: {elapsed:.2}s");
        println!("Note: timestamps are local monotonic receive/read times, not simulator timestamps. No zero-loss or atomic-snapshot guarantee is claimed.");
    }
}

#[cfg(windows)]
fn main() {
    windows_impl::run();
}
