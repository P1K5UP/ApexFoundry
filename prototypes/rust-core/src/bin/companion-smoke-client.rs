#[cfg(not(windows))]
fn main() {
    eprintln!("The companion smoke client is Windows-only.");
}

#[cfg(windows)]
mod windows_client {
    use apexfoundry_core_prototype::companion_protocol::{
        Frame, MessageType, FRAME_PREFIX_BYTES, MAX_FRAME_PAYLOAD, MIN_FRAME_PAYLOAD,
    };
    use std::ffi::c_void;
    use std::fs::File;
    use std::io::{self, Read, Write};
    use std::os::windows::io::FromRawHandle;
    use std::ptr;

    const PIPE_NAME: &str = r"\\.\pipe\ApexFoundry.Companion.v1";
    const GENERIC_READ: u32 = 0x80000000;
    const GENERIC_WRITE: u32 = 0x40000000;
    const OPEN_EXISTING: u32 = 3;
    const INVALID_HANDLE_VALUE: *mut c_void = -1isize as *mut c_void;

    #[link(name = "kernel32")]
    extern "system" {
        fn WaitNamedPipeW(name: *const u16, timeout_ms: u32) -> i32;
        fn CreateFileW(
            name: *const u16,
            desired_access: u32,
            share_mode: u32,
            security_attributes: *mut c_void,
            creation_disposition: u32,
            flags_and_attributes: u32,
            template_file: *mut c_void,
        ) -> *mut c_void;
    }

    fn wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn connect() -> io::Result<File> {
        let name = wide(PIPE_NAME);
        if unsafe { WaitNamedPipeW(name.as_ptr(), 5_000) } == 0 {
            return Err(io::Error::last_os_error());
        }
        let handle = unsafe {
            CreateFileW(
                name.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                0,
                ptr::null_mut(),
                OPEN_EXISTING,
                0,
                ptr::null_mut(),
            )
        };
        if handle == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: CreateFileW returned a valid handle and ownership transfers to File.
        Ok(unsafe { File::from_raw_handle(handle) })
    }

    fn exchange(pipe: &mut File, request: Frame, expected: MessageType) -> io::Result<Frame> {
        let encoded = request
            .encode()
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, format!("{error:?}")))?;
        pipe.write_all(&encoded)?;
        pipe.flush()?;

        let mut prefix = [0u8; FRAME_PREFIX_BYTES];
        pipe.read_exact(&mut prefix)?;
        let payload_length = u32::from_le_bytes(prefix) as usize;
        if !(MIN_FRAME_PAYLOAD..=MAX_FRAME_PAYLOAD).contains(&payload_length) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid response frame length",
            ));
        }
        let mut response = Vec::with_capacity(FRAME_PREFIX_BYTES + payload_length);
        response.extend_from_slice(&prefix);
        response.resize(FRAME_PREFIX_BYTES + payload_length, 0);
        pipe.read_exact(&mut response[FRAME_PREFIX_BYTES..])?;
        let frame = Frame::decode(&response)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, format!("{error:?}")))?;
        if frame.message_type != expected || frame.request_id != request.request_id {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "response type or request ID mismatch",
            ));
        }
        Ok(frame)
    }

    pub fn run() -> io::Result<()> {
        println!("Connecting to {PIPE_NAME}");
        let mut pipe = connect()?;

        let health = exchange(
            &mut pipe,
            Frame::new(MessageType::HealthRequest, 1, vec![]).map_err(|error| {
                io::Error::new(io::ErrorKind::InvalidInput, format!("{error:?}"))
            })?,
            MessageType::HealthResponse,
        )?;
        if health.body.len() < 3 || health.body[0] != 1 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "companion did not report ready",
            ));
        }
        let version_length = u16::from_le_bytes([health.body[1], health.body[2]]) as usize;
        if health.body.len() != 3 + version_length {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid health response body",
            ));
        }
        let version = std::str::from_utf8(&health.body[3..]).map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidData, "invalid companion version text")
        })?;
        println!(
            "Health: READY; protocol {}; companion {}",
            health.version, version
        );

        let status = exchange(
            &mut pipe,
            Frame::new(MessageType::SessionStatusRequest, 2, vec![]).map_err(|error| {
                io::Error::new(io::ErrorKind::InvalidInput, format!("{error:?}"))
            })?,
            MessageType::SessionStatusResponse,
        )?;
        if status.body.len() != 79
            || status.body[0] != 0
            || status.body[1] != 0
            || status.body[2] != 0
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "unexpected idle capture status",
            ));
        }
        println!("Session status: capture inactive; sources not started");

        let start_one = exchange(
            &mut pipe,
            Frame::new(MessageType::StartCaptureRequest, 3, vec![]).map_err(|error| {
                io::Error::new(io::ErrorKind::InvalidInput, format!("{error:?}"))
            })?,
            MessageType::StartCaptureResponse,
        )?;
        if start_one.body.len() != 9 || start_one.body[0] != 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "capture start was not accepted",
            ));
        }
        let capture_id = u64::from_le_bytes(start_one.body[1..9].try_into().unwrap());
        println!("Capture start: accepted; id {capture_id}");

        // Allow the companion's bounded UDP handshake retry window to complete.
        std::thread::sleep(std::time::Duration::from_secs(9));
        let active = exchange(
            &mut pipe,
            Frame::new(MessageType::SessionStatusRequest, 4, vec![]).map_err(|error| {
                io::Error::new(io::ErrorKind::InvalidInput, format!("{error:?}"))
            })?,
            MessageType::SessionStatusResponse,
        )?;
        if active.body.len() != 79 || active.body[0] != 1 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "capture status did not become active",
            ));
        }
        let active_id = u64::from_le_bytes(active.body[3..11].try_into().unwrap());
        if active_id != capture_id {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "capture ID changed unexpectedly",
            ));
        }
        let physics_samples = u64::from_le_bytes(active.body[11..19].try_into().unwrap());
        let udp_packets = u64::from_le_bytes(active.body[27..35].try_into().unwrap());
        println!("Capture status: active; physics state {}; UDP state {}; physics samples {}; valid UDP packets {}", active.body[1], active.body[2], physics_samples, udp_packets);

        let stop_one = exchange(
            &mut pipe,
            Frame::new(MessageType::StopCaptureRequest, 5, vec![]).map_err(|error| {
                io::Error::new(io::ErrorKind::InvalidInput, format!("{error:?}"))
            })?,
            MessageType::StopCaptureResponse,
        )?;
        if stop_one.body.len() != 9 || stop_one.body[0] != 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "capture stop was not acknowledged",
            ));
        }
        println!("Capture stop: acknowledged");

        let start_two = exchange(
            &mut pipe,
            Frame::new(MessageType::StartCaptureRequest, 6, vec![]).map_err(|error| {
                io::Error::new(io::ErrorKind::InvalidInput, format!("{error:?}"))
            })?,
            MessageType::StartCaptureResponse,
        )?;
        if start_two.body.len() != 9 || start_two.body[0] != 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "capture restart was not accepted",
            ));
        }
        let second_id = u64::from_le_bytes(start_two.body[1..9].try_into().unwrap());
        if second_id <= capture_id {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "capture ID did not advance after restart",
            ));
        }
        let stop_two = exchange(
            &mut pipe,
            Frame::new(MessageType::StopCaptureRequest, 7, vec![]).map_err(|error| {
                io::Error::new(io::ErrorKind::InvalidInput, format!("{error:?}"))
            })?,
            MessageType::StopCaptureResponse,
        )?;
        if stop_two.body.len() != 9 || stop_two.body[0] != 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "capture restart stop was not acknowledged",
            ));
        }
        println!("Capture restart: accepted and stopped; id {second_id}");

        let shutdown = exchange(
            &mut pipe,
            Frame::new(MessageType::ShutdownRequest, 8, vec![]).map_err(|error| {
                io::Error::new(io::ErrorKind::InvalidInput, format!("{error:?}"))
            })?,
            MessageType::ShutdownResponse,
        )?;
        if !shutdown.body.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "shutdown acknowledgement body must be empty",
            ));
        }
        println!("Shutdown: acknowledged");
        Ok(())
    }
}

#[cfg(windows)]
fn main() {
    if let Err(error) = windows_client::run() {
        eprintln!("Companion smoke client failed: {error}");
        std::process::exit(1);
    }
}
