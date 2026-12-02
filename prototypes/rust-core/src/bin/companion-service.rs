#[cfg(not(windows))]
fn main() {
    eprintln!("The ApexFoundry companion service is Windows-only.");
}

#[cfg(windows)]
#[path = "../ac_capture.rs"]
mod ac_capture;

#[cfg(windows)]
mod windows_service {
    use super::ac_capture::CaptureController;
    use apexfoundry_core_prototype::companion_protocol::{
        Frame, MessageType, ProtocolError, FRAME_PREFIX_BYTES, MAX_FRAME_PAYLOAD,
        MIN_FRAME_PAYLOAD, PROTOCOL_VERSION,
    };
    use std::ffi::c_void;
    use std::io;
    use std::mem::size_of;
    use std::ptr;
    use std::thread;
    use std::time::{Duration, Instant};

    const PIPE_NAME: &str = r"\\.\pipe\ApexFoundry.Companion.v1";
    const TOKEN_QUERY: u32 = 0x0008;
    const TOKEN_GROUPS_CLASS: u32 = 2;
    const SE_GROUP_LOGON_ID: u32 = 0xC0000000;
    const SDDL_REVISION_1: u32 = 1;
    const PIPE_ACCESS_DUPLEX: u32 = 0x00000003;
    const FILE_FLAG_FIRST_PIPE_INSTANCE: u32 = 0x00080000;
    const PIPE_TYPE_BYTE: u32 = 0;
    const PIPE_READMODE_BYTE: u32 = 0;
    const PIPE_WAIT: u32 = 0;
    const PIPE_REJECT_REMOTE_CLIENTS: u32 = 0x00000008;
    const ERROR_PIPE_CONNECTED: i32 = 535;
    const ERROR_INSUFFICIENT_BUFFER: i32 = 122;
    const INVALID_HANDLE_VALUE: *mut c_void = -1isize as *mut c_void;
    const PIPE_BUFFER_BYTES: u32 = 8192;
    const FRAME_TIMEOUT: Duration = Duration::from_secs(5);

    #[repr(C)]
    struct SecurityAttributes {
        length: u32,
        security_descriptor: *mut c_void,
        inherit_handle: i32,
    }

    #[repr(C)]
    struct SidAndAttributes {
        sid: *mut c_void,
        attributes: u32,
    }

    #[repr(C)]
    struct TokenGroups {
        group_count: u32,
        groups: [SidAndAttributes; 1],
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn CloseHandle(handle: *mut c_void) -> i32;
        fn LocalFree(memory: *mut c_void) -> *mut c_void;
        fn CreateNamedPipeW(
            name: *const u16,
            open_mode: u32,
            pipe_mode: u32,
            max_instances: u32,
            out_buffer_size: u32,
            in_buffer_size: u32,
            default_timeout: u32,
            security_attributes: *mut SecurityAttributes,
        ) -> *mut c_void;
        fn ConnectNamedPipe(pipe: *mut c_void, overlapped: *mut c_void) -> i32;
        fn DisconnectNamedPipe(pipe: *mut c_void) -> i32;
        fn PeekNamedPipe(
            pipe: *mut c_void,
            buffer: *mut c_void,
            buffer_size: u32,
            bytes_read: *mut u32,
            bytes_available: *mut u32,
            bytes_left_this_message: *mut u32,
        ) -> i32;
        fn ReadFile(
            file: *mut c_void,
            buffer: *mut u8,
            bytes_to_read: u32,
            bytes_read: *mut u32,
            overlapped: *mut c_void,
        ) -> i32;
        fn WriteFile(
            file: *mut c_void,
            buffer: *const u8,
            bytes_to_write: u32,
            bytes_written: *mut u32,
            overlapped: *mut c_void,
        ) -> i32;
    }

    #[link(name = "advapi32")]
    extern "system" {
        fn OpenProcessToken(process: *mut c_void, access: u32, token: *mut *mut c_void) -> i32;
        fn GetTokenInformation(
            token: *mut c_void,
            information_class: u32,
            information: *mut c_void,
            information_length: u32,
            return_length: *mut u32,
        ) -> i32;
        fn ConvertSidToStringSidW(sid: *mut c_void, string_sid: *mut *mut u16) -> i32;
        fn ConvertStringSecurityDescriptorToSecurityDescriptorW(
            string_security_descriptor: *const u16,
            revision: u32,
            security_descriptor: *mut *mut c_void,
            security_descriptor_size: *mut u32,
        ) -> i32;
    }

    fn wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn last_error() -> io::Error {
        io::Error::last_os_error()
    }

    struct OwnedHandle(*mut c_void);

    impl Drop for OwnedHandle {
        fn drop(&mut self) {
            if !self.0.is_null() && self.0 != INVALID_HANDLE_VALUE {
                unsafe { CloseHandle(self.0) };
            }
        }
    }

    struct LocalMemory(*mut c_void);

    impl Drop for LocalMemory {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe { LocalFree(self.0) };
            }
        }
    }

    fn current_logon_sid_string() -> io::Result<String> {
        let mut token = ptr::null_mut();
        if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) } == 0 {
            return Err(last_error());
        }
        let token = OwnedHandle(token);

        let mut required = 0u32;
        let first = unsafe {
            GetTokenInformation(
                token.0,
                TOKEN_GROUPS_CLASS,
                ptr::null_mut(),
                0,
                &mut required,
            )
        };
        if first != 0 || last_error().raw_os_error() != Some(ERROR_INSUFFICIENT_BUFFER) {
            return Err(last_error());
        }
        if required < size_of::<TokenGroups>() as u32 || required > 1024 * 1024 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "unexpected token group buffer size",
            ));
        }

        // u64 storage provides alignment suitable for TOKEN_GROUPS and SID_AND_ATTRIBUTES.
        let words = (required as usize).div_ceil(size_of::<u64>());
        let mut storage = vec![0u64; words];
        let mut returned = 0u32;
        if unsafe {
            GetTokenInformation(
                token.0,
                TOKEN_GROUPS_CLASS,
                storage.as_mut_ptr().cast(),
                required,
                &mut returned,
            )
        } == 0
        {
            return Err(last_error());
        }

        let groups = unsafe { &*(storage.as_ptr().cast::<TokenGroups>()) };
        let group_offset =
            size_of::<u32>().next_multiple_of(std::mem::align_of::<SidAndAttributes>());
        let group_bytes = (groups.group_count as usize)
            .checked_mul(size_of::<SidAndAttributes>())
            .ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "token group count overflow")
            })?;
        let required_group_bytes = group_offset.checked_add(group_bytes).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "token group buffer size overflow",
            )
        })?;
        if required_group_bytes > returned as usize || required_group_bytes > required as usize {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "token group buffer was truncated",
            ));
        }
        let base = storage.as_ptr().cast::<u8>();
        let first_group = unsafe { base.add(group_offset).cast::<SidAndAttributes>() };

        let mut logon_sid = ptr::null_mut();
        for index in 0..groups.group_count as usize {
            let entry = unsafe { &*first_group.add(index) };
            if entry.attributes & SE_GROUP_LOGON_ID == SE_GROUP_LOGON_ID {
                logon_sid = entry.sid;
                break;
            }
        }
        if logon_sid.is_null() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "current logon SID was not present in token groups",
            ));
        }

        let mut sid_text = ptr::null_mut();
        if unsafe { ConvertSidToStringSidW(logon_sid, &mut sid_text) } == 0 {
            return Err(last_error());
        }
        let sid_text = LocalMemory(sid_text.cast());
        let mut length = 0usize;
        unsafe {
            while *sid_text.0.cast::<u16>().add(length) != 0 {
                length += 1;
            }
        }
        let units = unsafe { std::slice::from_raw_parts(sid_text.0.cast::<u16>(), length) };
        String::from_utf16(units).map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidData, "logon SID was not valid UTF-16")
        })
    }

    fn create_secure_pipe() -> io::Result<OwnedHandle> {
        let logon_sid = current_logon_sid_string()?;
        let sddl = wide(&format!("D:P(A;;GA;;;{logon_sid})"));
        let mut descriptor = ptr::null_mut();
        if unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                sddl.as_ptr(),
                SDDL_REVISION_1,
                &mut descriptor,
                ptr::null_mut(),
            )
        } == 0
        {
            return Err(last_error());
        }
        let descriptor = LocalMemory(descriptor);
        let mut attributes = SecurityAttributes {
            length: size_of::<SecurityAttributes>() as u32,
            security_descriptor: descriptor.0,
            inherit_handle: 0,
        };
        let name = wide(PIPE_NAME);
        let pipe = unsafe {
            CreateNamedPipeW(
                name.as_ptr(),
                PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                1,
                PIPE_BUFFER_BYTES,
                PIPE_BUFFER_BYTES,
                0,
                &mut attributes,
            )
        };
        if pipe == INVALID_HANDLE_VALUE {
            return Err(last_error());
        }
        Ok(OwnedHandle(pipe))
    }

    fn read_exact_before(
        pipe: *mut c_void,
        output: &mut [u8],
        deadline: Instant,
    ) -> io::Result<()> {
        let mut offset = 0usize;
        while offset < output.len() {
            if Instant::now() >= deadline {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "named-pipe frame read timed out",
                ));
            }
            let mut available = 0u32;
            if unsafe {
                PeekNamedPipe(
                    pipe,
                    ptr::null_mut(),
                    0,
                    ptr::null_mut(),
                    &mut available,
                    ptr::null_mut(),
                )
            } == 0
            {
                return Err(last_error());
            }
            if available == 0 {
                thread::sleep(Duration::from_millis(2));
                continue;
            }
            let count = available.min((output.len() - offset) as u32);
            let mut received = 0u32;
            if unsafe {
                ReadFile(
                    pipe,
                    output[offset..].as_mut_ptr(),
                    count,
                    &mut received,
                    ptr::null_mut(),
                )
            } == 0
            {
                return Err(last_error());
            }
            if received == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "client closed the pipe",
                ));
            }
            offset += received as usize;
        }
        Ok(())
    }

    fn read_frame(pipe: *mut c_void) -> Result<Frame, String> {
        let deadline = Instant::now() + FRAME_TIMEOUT;
        let mut prefix = [0u8; FRAME_PREFIX_BYTES];
        read_exact_before(pipe, &mut prefix, deadline).map_err(|error| error.to_string())?;
        let payload_length = u32::from_le_bytes(prefix) as usize;
        if !(MIN_FRAME_PAYLOAD..=MAX_FRAME_PAYLOAD).contains(&payload_length) {
            return Err(format!("invalid frame payload length: {payload_length}"));
        }
        let mut bytes = Vec::with_capacity(FRAME_PREFIX_BYTES + payload_length);
        bytes.extend_from_slice(&prefix);
        bytes.resize(FRAME_PREFIX_BYTES + payload_length, 0);
        read_exact_before(pipe, &mut bytes[FRAME_PREFIX_BYTES..], deadline)
            .map_err(|error| error.to_string())?;
        Frame::decode(&bytes)
            .map_err(|error: ProtocolError| format!("invalid protocol frame: {error:?}"))
    }

    fn write_frame(pipe: *mut c_void, frame: &Frame) -> io::Result<()> {
        let bytes = frame
            .encode()
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, format!("{error:?}")))?;
        let mut offset = 0usize;
        while offset < bytes.len() {
            let mut written = 0u32;
            if unsafe {
                WriteFile(
                    pipe,
                    bytes[offset..].as_ptr(),
                    (bytes.len() - offset) as u32,
                    &mut written,
                    ptr::null_mut(),
                )
            } == 0
            {
                return Err(last_error());
            }
            if written == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::WriteZero,
                    "named-pipe write returned zero",
                ));
            }
            offset += written as usize;
        }
        Ok(())
    }

    fn response_for(request: Frame, capture: &mut CaptureController) -> io::Result<(Frame, bool)> {
        if !request.body.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "request body must be empty in P1",
            ));
        }
        let (message_type, body, shutdown) = match request.message_type {
            MessageType::HealthRequest => {
                let version = env!("CARGO_PKG_VERSION").as_bytes();
                let mut body = Vec::with_capacity(3 + version.len());
                body.push(1); // service state: ready
                body.extend_from_slice(&(version.len() as u16).to_le_bytes());
                body.extend_from_slice(version);
                (MessageType::HealthResponse, body, false)
            }
            MessageType::SessionStatusRequest => {
                let snapshot = capture.snapshot();
                let mut body = Vec::with_capacity(79);
                body.push(u8::from(snapshot.running));
                body.push(snapshot.physics_state);
                body.push(snapshot.udp_state);
                body.extend_from_slice(&snapshot.capture_id.to_le_bytes());
                body.extend_from_slice(&snapshot.physics_samples.to_le_bytes());
                body.extend_from_slice(&snapshot.physics_missed_slots.to_le_bytes());
                body.extend_from_slice(&snapshot.udp_valid_packets.to_le_bytes());
                body.extend_from_slice(&snapshot.udp_other_packets.to_le_bytes());
                body.extend_from_slice(&snapshot.latest_throttle.to_le_bytes());
                body.extend_from_slice(&snapshot.latest_brake.to_le_bytes());
                body.extend_from_slice(&snapshot.latest_gear_raw.to_le_bytes());
                body.extend_from_slice(&snapshot.latest_rpm.to_le_bytes());
                body.extend_from_slice(&snapshot.latest_speed_kmh.to_le_bytes());
                body.extend_from_slice(&snapshot.latest_physics_elapsed_ns.to_le_bytes());
                body.extend_from_slice(&snapshot.latest_udp_elapsed_ns.to_le_bytes());
                (MessageType::SessionStatusResponse, body, false)
            }
            MessageType::StartCaptureRequest => {
                let (result, capture_id) = match capture.start() {
                    Ok(id) => (0u8, id),
                    Err(_) => (1u8, capture.snapshot().capture_id),
                };
                let mut body = vec![result];
                body.extend_from_slice(&capture_id.to_le_bytes());
                (MessageType::StartCaptureResponse, body, false)
            }
            MessageType::StopCaptureRequest => {
                let previous_id = capture.snapshot().capture_id;
                let stopped = capture.stop();
                let mut body = vec![u8::from(!stopped)];
                body.extend_from_slice(&previous_id.to_le_bytes());
                (MessageType::StopCaptureResponse, body, false)
            }
            MessageType::ShutdownRequest => {
                let _ = capture.stop();
                (MessageType::ShutdownResponse, vec![], true)
            }
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "message type is not a host request",
                ));
            }
        };
        let response = Frame::new(message_type, request.request_id, body)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, format!("{error:?}")))?;
        Ok((response, shutdown))
    }

    fn serve_connection(pipe: *mut c_void, capture: &mut CaptureController) -> bool {
        loop {
            let request = match read_frame(pipe) {
                Ok(value) => value,
                Err(error) => {
                    eprintln!("Client rejected or disconnected: {error}");
                    return false;
                }
            };
            let (response, shutdown) = match response_for(request, capture) {
                Ok(value) => value,
                Err(error) => {
                    eprintln!("Client request rejected: {error}");
                    return false;
                }
            };
            if let Err(error) = write_frame(pipe, &response) {
                eprintln!("Response write failed: {error}");
                return false;
            }
            if shutdown {
                println!("Shutdown request acknowledged.");
                return true;
            }
        }
    }

    pub fn run() -> io::Result<()> {
        println!("ApexFoundry local companion prototype");
        println!("Pipe: {PIPE_NAME}");
        println!("Access: current logon SID only; remote clients rejected");
        println!("Protocol v{PROTOCOL_VERSION}; max payload {MAX_FRAME_PAYLOAD} bytes");
        println!("Read-only AC2014 acquisition is available on explicit capture start; no telemetry is persisted.");
        let mut capture = CaptureController::default();

        loop {
            let pipe = create_secure_pipe()?;
            let connected = unsafe { ConnectNamedPipe(pipe.0, ptr::null_mut()) };
            if connected == 0 && last_error().raw_os_error() != Some(ERROR_PIPE_CONNECTED) {
                return Err(last_error());
            }

            let shutdown = serve_connection(pipe.0, &mut capture);
            unsafe { DisconnectNamedPipe(pipe.0) };
            if shutdown {
                return Ok(());
            }
        }
    }
}

#[cfg(windows)]
fn main() {
    if let Err(error) = windows_service::run() {
        eprintln!("Companion service failed: {error}");
        std::process::exit(1);
    }
}
