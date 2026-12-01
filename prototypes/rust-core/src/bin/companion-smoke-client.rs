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
            return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid response frame length"));
        }
        let mut response = Vec::with_capacity(FRAME_PREFIX_BYTES + payload_length);
        response.extend_from_slice(&prefix);
        response.resize(FRAME_PREFIX_BYTES + payload_length, 0);
        pipe.read_exact(&mut response[FRAME_PREFIX_BYTES..])?;
        let frame = Frame::decode(&response)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, format!("{error:?}")))?;
        if frame.message_type != expected || frame.request_id != request.request_id {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "response type or request ID mismatch"));
        }
        Ok(frame)
    }

    pub fn run() -> io::Result<()> {
        println!("Connecting to {PIPE_NAME}");
        let mut pipe = connect()?;

        let health = exchange(
            &mut pipe,
            Frame::new(MessageType::HealthRequest, 1, vec![])
                .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, format!("{error:?}")))?,
            MessageType::HealthResponse,
        )?;
        if health.body.len() < 3 || health.body[0] != 1 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "companion did not report ready"));
        }
        let version_length = u16::from_le_bytes([health.body[1], health.body[2]]) as usize;
        if health.body.len() != 3 + version_length {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid health response body"));
        }
        let version = std::str::from_utf8(&health.body[3..])
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid companion version text"))?;
        println!("Health: READY; protocol {}; companion {}", health.version, version);

        let status = exchange(
            &mut pipe,
            Frame::new(MessageType::SessionStatusRequest, 2, vec![])
                .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, format!("{error:?}")))?,
            MessageType::SessionStatusResponse,
        )?;
        if status.body != [0, 0] {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "unexpected idle session status"));
        }
        println!("Session status: simulator disconnected; capture inactive");

        for (request_type, response_type, request_id, label) in [
            (MessageType::StartCaptureRequest, MessageType::StartCaptureResponse, 3, "start"),
            (MessageType::StopCaptureRequest, MessageType::StopCaptureResponse, 4, "stop"),
        ] {
            let response = exchange(
                &mut pipe,
                Frame::new(request_type, request_id, vec![])
                    .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, format!("{error:?}")))?,
                response_type,
            )?;
            if response.body != [1] {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "capture request did not return NotImplemented"));
            }
            println!("Capture {label}: NotImplemented (no recorder is present)");
        }

        let shutdown = exchange(
            &mut pipe,
            Frame::new(MessageType::ShutdownRequest, 5, vec![])
                .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, format!("{error:?}")))?,
            MessageType::ShutdownResponse,
        )?;
        if !shutdown.body.is_empty() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "shutdown acknowledgement body must be empty"));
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
