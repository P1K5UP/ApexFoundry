#[cfg(not(windows))]
fn main() {
    eprintln!("The malformed-frame test client is Windows-only.");
}

#[cfg(windows)]
fn main() {
    use std::ffi::c_void;
    use std::io::Write;
    use std::os::windows::io::FromRawHandle;
    use std::ptr;

    const PIPE_NAME: &str = r"\\.\pipe\ApexFoundry.Companion.v1";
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

    let name: Vec<u16> = PIPE_NAME.encode_utf16().chain(std::iter::once(0)).collect();
    if unsafe { WaitNamedPipeW(name.as_ptr(), 5_000) } == 0 {
        eprintln!("WaitNamedPipe failed: {}", std::io::Error::last_os_error());
        std::process::exit(1);
    }
    let handle = unsafe {
        CreateFileW(
            name.as_ptr(),
            GENERIC_WRITE,
            0,
            ptr::null_mut(),
            OPEN_EXISTING,
            0,
            ptr::null_mut(),
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        eprintln!("CreateFile failed: {}", std::io::Error::last_os_error());
        std::process::exit(1);
    }

    // SAFETY: CreateFileW returned a valid handle and ownership transfers to File.
    let mut pipe = unsafe { std::fs::File::from_raw_handle(handle) };
    // A zero payload length violates the protocol's minimum 8-byte payload.
    if let Err(error) = pipe.write_all(&0u32.to_le_bytes()) {
        eprintln!("Malformed frame write failed: {error}");
        std::process::exit(1);
    }
    println!("Sent deliberately invalid frame prefix (payload length 0).");
    println!("The service should reject this connection and continue listening.");
}
