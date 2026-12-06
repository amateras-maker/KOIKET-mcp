// Shared client logic: talk to the running KOIKET (starting it if needed).
#[path = "pipe.rs"]
#[allow(dead_code)]
pub mod pipe;

use serde_json::{json, Value};
use std::time::{Duration, Instant};

pub fn find_app() -> Option<std::path::PathBuf> {
    if let Ok(path) = std::env::var("KOIKET_EXE") { return Some(path.into()); }
    let me = std::env::current_exe().ok()?;
    let dir = me.parent()?;
    for name in ["koiket.exe", "KOIKET.exe"] {
        let candidate = dir.join(name);
        if candidate.is_file() { return Some(candidate); }
    }
    None
}

// The app must not inherit this tool's stdin/stdout/stderr: a caller that reads our output
// until EOF (a script, an MCP host) would otherwise block until the GUI exits.
fn launch(app: &std::path::Path) -> std::io::Result<()> {
    use std::process::{Command, Stdio};
    let mut command = Command::new(app);
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        // Rust starts children with handle inheritance on, so the redirected stdio of this
        // process would leak into the GUI even with Stdio::null. Make our own copies non-inheritable.
        use windows_sys::Win32::Foundation::SetHandleInformation;
        use windows_sys::Win32::System::Console::{GetStdHandle, STD_ERROR_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE};
        for which in [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
            unsafe {
                let handle = GetStdHandle(which);
                if !handle.is_null() && handle as isize != -1 { SetHandleInformation(handle, 1, 0); }
            }
        }
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        command.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }
    command.spawn().map(|_| ())
}

// Send one request; if KOIKET is not running, start it and wait until it answers.
pub fn call(client: &str, mut request: Value) -> Result<Value, String> {
    request["client"] = json!(client);
    let payload = serde_json::to_vec(&request).map_err(|e| e.to_string())?;
    let name = pipe::pipe_name().map_err(|e| format!("cannot determine the pipe name: {e}"))?;
    let mut started = false;
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        match pipe::request(&name, &payload) {
            Ok(bytes) => return serde_json::from_slice(&bytes).map_err(|e| format!("invalid response: {e}")),
            Err(error) => {
                if !started {
                    let app = find_app().ok_or_else(|| format!("KOIKET is not running and koiket.exe was not found next to this tool ({error})"))?;
                    launch(&app).map_err(|e| format!("could not start KOIKET: {e}"))?;
                    started = true;
                }
                if Instant::now() > deadline { return Err(format!("KOIKET did not become ready: {error}")); }
                std::thread::sleep(Duration::from_millis(300));
            }
        }
    }
}

pub fn render_error(response: &Value) -> String {
    let error = &response["error"];
    let mut text = format!("{}: {}", error["code"].as_str().unwrap_or("E_ERROR"), error["message"].as_str().unwrap_or(""));
    if let (Some(line), Some(col)) = (error["line"].as_u64(), error["col"].as_u64()) { text.push_str(&format!(" [line {line}, col {col}]")); }
    if error.get("preflight").is_some() {
        if let Ok(details) = serde_json::to_string_pretty(error) { text.push_str(&format!("\n{details}")); }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_text_includes_position() {
        let response = json!({ "ok": false, "error": { "code": "E_SYNTAX", "message": "bad", "line": 2, "col": 5 } });
        assert_eq!(render_error(&response), "E_SYNTAX: bad [line 2, col 5]");
    }
}
