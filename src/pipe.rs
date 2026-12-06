// Named-pipe transport shared by the app (server) and koiket-cli / koiket-mcp
// (clients). Frames are a 4-byte little-endian length followed by UTF-8 JSON.
// The pipe is \\.\pipe\koiket-<user SID>, created with a DACL that only allows
// the current user (and never remote clients). Another process of the SAME user
// can still connect: that is why the MCP side is additionally gated by a setting.

use std::io::{self, Read, Write};

pub const MAX_REQUEST: usize = 16 * 1024 * 1024;
pub const MAX_RESPONSE: usize = 256 * 1024 * 1024;

pub fn read_frame<R: Read>(reader: &mut R, max: usize) -> io::Result<Vec<u8>> {
    let mut len = [0u8; 4];
    reader.read_exact(&mut len)?;
    let size = u32::from_le_bytes(len) as usize;
    if size > max {
        return Err(io::Error::new(io::ErrorKind::InvalidData, format!("frame of {size} bytes exceeds the {max} byte limit")));
    }
    let mut data = vec![0u8; size];
    reader.read_exact(&mut data)?;
    Ok(data)
}

pub fn write_frame<W: Write>(writer: &mut W, data: &[u8]) -> io::Result<()> {
    let size = u32::try_from(data.len()).map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "frame too large"))?;
    writer.write_all(&size.to_le_bytes())?;
    writer.write_all(data)?;
    writer.flush()
}

#[cfg(windows)]
pub use win::{current_user_sid, open_client, pipe_name, request, Server};

#[cfg(windows)]
mod win {
    use super::{read_frame, write_frame, MAX_REQUEST, MAX_RESPONSE};
    use std::fs::{File, OpenOptions};
    use std::io;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::io::FromRawHandle;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::Arc;
    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, LocalFree, ERROR_PIPE_BUSY, ERROR_PIPE_CONNECTED, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Security::Authorization::{ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW};
    use windows_sys::Win32::Security::{GetTokenInformation, TokenUser, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER};
    use windows_sys::Win32::Storage::FileSystem::{FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_ACCESS_DUPLEX};
    use windows_sys::Win32::System::Pipes::{ConnectNamedPipe, CreateNamedPipeW, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES, PIPE_WAIT};
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    const MAX_CONNECTIONS: usize = 16;

    fn wide(text: &str) -> Vec<u16> {
        std::ffi::OsStr::new(text).encode_wide().chain(Some(0)).collect()
    }

    pub fn current_user_sid() -> io::Result<String> {
        unsafe {
            let mut token: HANDLE = std::ptr::null_mut();
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
                return Err(io::Error::last_os_error());
            }
            let result = (|| {
                let mut needed = 0u32;
                GetTokenInformation(token, TokenUser, std::ptr::null_mut(), 0, &mut needed);
                if needed == 0 { return Err(io::Error::last_os_error()); }
                let mut buffer = vec![0u8; needed as usize];
                if GetTokenInformation(token, TokenUser, buffer.as_mut_ptr() as *mut _, needed, &mut needed) == 0 {
                    return Err(io::Error::last_os_error());
                }
                let user = &*(buffer.as_ptr() as *const TOKEN_USER);
                let mut text: *mut u16 = std::ptr::null_mut();
                if ConvertSidToStringSidW(user.User.Sid, &mut text) == 0 { return Err(io::Error::last_os_error()); }
                let mut length = 0usize;
                while *text.add(length) != 0 { length += 1; }
                let sid = String::from_utf16_lossy(std::slice::from_raw_parts(text, length));
                LocalFree(text as *mut _);
                Ok(sid)
            })();
            CloseHandle(token);
            result
        }
    }

    pub fn pipe_name() -> io::Result<String> {
        Ok(format!(r"\\.\pipe\koiket-{}", current_user_sid()?))
    }

    fn create_instance(name: &str, sid: &str, first: bool) -> io::Result<HANDLE> {
        unsafe {
            let sddl = wide(&format!("D:P(A;;GA;;;{sid})"));
            let mut descriptor: *mut core::ffi::c_void = std::ptr::null_mut();
            if ConvertStringSecurityDescriptorToSecurityDescriptorW(sddl.as_ptr(), 1, &mut descriptor, std::ptr::null_mut()) == 0 {
                return Err(io::Error::last_os_error());
            }
            let attributes = SECURITY_ATTRIBUTES { nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32, lpSecurityDescriptor: descriptor, bInheritHandle: 0 };
            let mut open_mode = PIPE_ACCESS_DUPLEX;
            if first { open_mode |= FILE_FLAG_FIRST_PIPE_INSTANCE; }
            let handle = CreateNamedPipeW(
                wide(name).as_ptr(),
                open_mode,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                PIPE_UNLIMITED_INSTANCES,
                1 << 16,
                1 << 16,
                0,
                &attributes,
            );
            let error = io::Error::last_os_error();
            LocalFree(descriptor);
            if handle == INVALID_HANDLE_VALUE { Err(error) } else { Ok(handle) }
        }
    }

    pub struct Server {
        name: String,
        stop: Arc<AtomicBool>,
    }

    impl Server {
        // Start serving. Fails if another process already owns the pipe name.
        pub fn start<F>(name: String, handler: F) -> io::Result<Server>
        where
            F: Fn(&str) -> String + Send + Sync + 'static,
        {
            let sid = current_user_sid()?;
            let first = create_instance(&name, &sid, true)?;
            let handler = Arc::new(handler);
            let stop = Arc::new(AtomicBool::new(false));
            let active = Arc::new(AtomicUsize::new(0));
            let server = Server { name: name.clone(), stop: stop.clone() };
            let first_raw = first as usize;
            std::thread::Builder::new().name("koiket-pipe".into()).spawn(move || {
                let mut pending = Some(first_raw as HANDLE);
                while !stop.load(Ordering::SeqCst) {
                    let handle = match pending.take() {
                        Some(handle) => handle,
                        None => match create_instance(&name, &sid, false) {
                            Ok(handle) => handle,
                            Err(_) => { std::thread::sleep(std::time::Duration::from_millis(200)); continue; }
                        },
                    };
                    let connected = unsafe { ConnectNamedPipe(handle, std::ptr::null_mut()) != 0 || GetLastError() == ERROR_PIPE_CONNECTED };
                    if !connected || stop.load(Ordering::SeqCst) || active.load(Ordering::SeqCst) >= MAX_CONNECTIONS {
                        unsafe { CloseHandle(handle); }
                        continue;
                    }
                    active.fetch_add(1, Ordering::SeqCst);
                    let handler = handler.clone();
                    let active = active.clone();
                    let raw = handle as usize;
                    std::thread::spawn(move || {
                        let mut file = unsafe { File::from_raw_handle(raw as HANDLE as *mut _) };
                        while let Ok(request) = read_frame(&mut file, MAX_REQUEST) {
                            let response = match std::str::from_utf8(&request) {
                                Ok(text) => handler(text),
                                Err(_) => r#"{"ok":false,"error":{"code":"E_PROTOCOL","message":"request is not UTF-8"}}"#.to_string(),
                            };
                            if write_frame(&mut file, response.as_bytes()).is_err() { break; }
                        }
                        active.fetch_sub(1, Ordering::SeqCst);
                    });
                }
            })?;
            Ok(server)
        }

        pub fn stop(&self) {
            self.stop.store(true, Ordering::SeqCst);
            let _ = OpenOptions::new().read(true).write(true).open(&self.name);
        }
    }

    // Send one request and wait for its response.
    pub fn request(name: &str, payload: &[u8]) -> io::Result<Vec<u8>> {
        let mut file = open_client(name, std::time::Duration::from_secs(5))?;
        write_frame(&mut file, payload)?;
        read_frame(&mut file, MAX_RESPONSE)
    }

    pub fn open_client(name: &str, wait: std::time::Duration) -> io::Result<File> {
        let deadline = std::time::Instant::now() + wait;
        loop {
            match OpenOptions::new().read(true).write(true).open(name) {
                Ok(file) => return Ok(file),
                Err(error) if error.raw_os_error() == Some(ERROR_PIPE_BUSY as i32) && std::time::Instant::now() < deadline => {
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
                Err(error) => return Err(error),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_round_trip_and_reject_oversize() {
        let mut buffer = Vec::new();
        write_frame(&mut buffer, "日本語".as_bytes()).unwrap();
        let mut cursor = std::io::Cursor::new(buffer);
        assert_eq!(read_frame(&mut cursor, 1024).unwrap(), "日本語".as_bytes());
        let mut big = Vec::new();
        write_frame(&mut big, &vec![b'x'; 2048]).unwrap();
        assert!(read_frame(&mut std::io::Cursor::new(big), 1024).is_err());
        assert!(read_frame(&mut std::io::Cursor::new(vec![1u8, 0]), 1024).is_err());
    }

    #[cfg(windows)]
    #[test]
    fn serves_requests_only_over_the_user_pipe() {
        let name = format!(r"\\.\pipe\koiket-test-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos());
        let server = Server::start(name.clone(), |text| format!("echo:{text}")).unwrap();
        assert_eq!(String::from_utf8(request(&name, "こんにちは".as_bytes()).unwrap()).unwrap(), "echo:こんにちは");
        // a second server cannot take over the same pipe name
        assert!(Server::start(name.clone(), |_| String::new()).is_err());
        // two requests on one connection
        let mut file = win_open(&name);
        write_frame(&mut file, b"a").unwrap();
        assert_eq!(read_frame(&mut file, 1024).unwrap(), b"echo:a");
        write_frame(&mut file, b"b").unwrap();
        assert_eq!(read_frame(&mut file, 1024).unwrap(), b"echo:b");
        // oversize request closes the connection without a response
        write_frame(&mut file, &vec![b'x'; MAX_REQUEST + 1]).ok();
        assert!(read_frame(&mut file, 1024).is_err());
        server.stop();
    }

    #[cfg(windows)]
    fn win_open(name: &str) -> std::fs::File {
        super::win::open_client(name, std::time::Duration::from_secs(5)).unwrap()
    }

    #[cfg(windows)]
    #[test]
    fn pipe_name_contains_the_current_user_sid() {
        let sid = current_user_sid().unwrap();
        assert!(sid.starts_with("S-1-5-"));
        assert_eq!(pipe_name().unwrap(), format!(r"\\.\pipe\koiket-{sid}"));
    }
}
