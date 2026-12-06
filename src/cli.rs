// koiket-cli: send restricted-Python code or file/state requests to the running KOIKET.
//   koiket-cli run "koiket.line((0,0),(10,0))"     run code
//   koiket-cli run -f script.py [--discard]         run a file
//   koiket-cli state | log | help [name] | ping
//   koiket-cli open <path> [--discard] | save [path]
//   koiket-cli --version
//   --compact (or KOIKET_COMPACT=1) prints one-line JSON, which is cheaper for AI agents and scripts.
// Exit codes: 0 ok, 1 KOIKET returned an error, 2 usage or connection problem.
use koiket_client::{call, render_error};
use serde_json::{json, Value};
use std::io::{BufRead, Read, Write};

fn usage() -> ! {
    eprintln!("usage: koiket-cli run <code> [--non-atomic] [--confirm-loss] | run -f <file> | repl | continue --session <session> --choice <number> [--value <value>] | state | drawing-state <section> [--revision <revision>] [--cursor <cursor>] [--limit <number>] [--filter <json>] | drawing-state-chunk <token> | log | help [name] | ping | open <path> [--discard] | preflight [path] | preflight-cancel <preparation-id> | save [path] [--confirm-loss --preparation-id <id>] [--document-id <id> --revision <revision>]\n  parts <action> [--root <path>] [--asset <name>] [--group <name>] [--name <name>] [--id <expected-id>] [--source <path>] [--to-asset <name>] [--to-group <name>] [--to-name <name>] [--token <token>] [--offset <n>] [--revision <revision>] [--point x,y] [--base x,y] [--preparation-id <id>] [--confirm|--confirm-loss]\n  parts save_preflight [--base x,y] | parts save_cancel --preparation-id <id>\n  pack <action> [--id <id>] [--group <group>] [--name <name>] [--mode merge|replace] [--token <token>] [--point x,y] [--confirm]\n  settings-capture | settings-prepare <path> [--replace] | settings-commit <token> [--confirm] | settings-cancel <token> | settings-export <path>\n  mouse <action> [x y [to_x to_y]] [--screen] | key <spec> | type <text> | dialog | answer <button> [text] | settings [json] | view [json] | shot <file.jpg|png> [scale] [--window] [--region x,y,w,h] [--full]");
    std::process::exit(2);
}

fn build(args: &[String]) -> Value {
    let discard = args.iter().any(|a| a == "--discard");
    let atomic = !args.iter().any(|a| a == "--non-atomic");
    let confirm_loss = args.iter().any(|a| a == "--confirm-loss");
    let rest: Vec<&String> = args.iter().skip(1).filter(|a| *a != "--discard" && *a != "--non-atomic" && *a != "--confirm-loss" && *a != "--overwrite").collect();
    match args.first().map(String::as_str) {
        Some("run") => {
            let code = if rest.first().map(|s| s.as_str()) == Some("-f") {
                let path = rest.get(1).unwrap_or_else(|| usage());
                std::fs::read_to_string(path).unwrap_or_else(|e| { eprintln!("cannot read {path}: {e}"); std::process::exit(2) })
            } else if rest.first().map(|s| s.as_str()) == Some("-") {
                let mut text = String::new();
                std::io::stdin().read_to_string(&mut text).unwrap_or_else(|e| { eprintln!("cannot read stdin: {e}"); std::process::exit(2) });
                text
            } else {
                rest.first().map(|s| s.to_string()).unwrap_or_else(|| usage())
            };
            // `discard` is honoured by file_new inside the code itself; the flag is for file operations
            json!({ "op": "run", "code": code, "atomic": atomic, "confirm_loss": confirm_loss })
        }
        Some("continue") => {
            let argument = |name: &str| args.iter().position(|item| item == name).and_then(|index| args.get(index + 1));
            let session = argument("--session").unwrap_or_else(|| usage());
            let choice = argument("--choice").and_then(|value| value.parse::<u32>().ok()).unwrap_or_else(|| usage());
            json!({ "op": "continue_recovery", "session": session, "choice": choice, "value": argument("--value") })
        }
        Some("state") => json!({ "op": "state" }),
        Some("drawing-state") => {
            let argument = |name: &str| args.iter().position(|item| item == name).and_then(|index| args.get(index + 1));
            let section = rest.first().unwrap_or_else(|| usage());
            let limit = argument("--limit").map(|value| value.parse::<u32>().unwrap_or_else(|_| usage()));
            let filter = argument("--filter").map(|value| serde_json::from_str::<Value>(value).unwrap_or_else(|error| { eprintln!("filter must be JSON: {error}"); std::process::exit(2) }));
            json!({ "op": "drawing_state", "section": section, "revision": argument("--revision"), "cursor": argument("--cursor"), "limit": limit, "filter": filter })
        }
        Some("drawing-state-chunk") => json!({ "op": "drawing_state_chunk", "token": rest.first().unwrap_or_else(|| usage()) }),
        Some("log") => json!({ "op": "log" }),
        Some("ping") => json!({ "op": "ping" }),
        Some("help") => json!({ "op": "help", "name": rest.first().map(|s| s.as_str()) }),
        Some("open") => json!({ "op": "file_open", "path": rest.first().unwrap_or_else(|| usage()), "discard": discard }),
        Some("preflight") => json!({ "op": "file_preflight", "path": rest.first().map(|value| value.as_str()) }),
        Some("preflight-cancel") => json!({ "op": "file_preflight_cancel", "preparation_id": rest.first().unwrap_or_else(|| usage()) }),
        Some("save") => {
            let mut path = None;
            let mut document_id = None;
            let mut revision = None;
            let mut preparation_id = None;
            let mut values = args.iter().skip(1);
            while let Some(value) = values.next() {
                match value.as_str() {
                    "--confirm-loss" => {},
                    "--document-id" => document_id = Some(values.next().unwrap_or_else(|| usage()).as_str()),
                    "--revision" => revision = Some(values.next().unwrap_or_else(|| usage()).as_str()),
                    "--preparation-id" => preparation_id = Some(values.next().unwrap_or_else(|| usage()).as_str()),
                    option if option.starts_with("--") || path.is_some() => usage(),
                    _ => path = Some(value.as_str()),
                }
            }
            json!({ "op": "file_save", "path": path, "confirm_loss": confirm_loss, "preparation_id": preparation_id, "document_id": document_id, "expected_revision": revision })
        }
        Some("mouse") => {
            // mouse <action> [x y [to_x to_y]] [--screen]
            let screen = args.iter().any(|a| a == "--screen");
            let nums: Vec<f64> = rest.iter().skip(1).filter(|a| a.as_str() != "--screen").filter_map(|a| a.parse().ok()).collect();
            let mut params = json!({ "action": rest.first().unwrap_or_else(|| usage()), "space": if screen { "screen" } else { "drawing" } });
            for (i, key) in ["x", "y", "to_x", "to_y"].iter().enumerate() { if let Some(n) = nums.get(i) { params[*key] = json!(n); } }
            json!({ "op": "mouse", "params": params })
        }
        Some("key") => json!({ "op": "key", "params": { "key": rest.first().unwrap_or_else(|| usage()) } }),
        Some("type") => json!({ "op": "key", "params": { "text": rest.first().unwrap_or_else(|| usage()) } }),
        Some("dialog") => json!({ "op": "dialog_get" }),
        Some("answer") => json!({ "op": "dialog_respond", "params": { "button": rest.first().unwrap_or_else(|| usage()), "text": rest.get(1) } }),
        Some("parts") => {
            let action = rest.first().unwrap_or_else(|| usage());
            let argument = |name: &str| args.iter().position(|item| item == name).and_then(|index| args.get(index + 1));
            let mut params = json!({ "action": action });
            for (flag, field) in [("--root", "root"), ("--asset", "asset"), ("--group", "group"), ("--name", "name"), ("--id", "expected_id"), ("--source", "source"), ("--token", "token"), ("--revision", "revision"), ("--preparation-id", "preparation_id")] {
                if let Some(value) = argument(flag) { params[field] = json!(value); }
            }
            if let Some(value) = argument("--offset") { params["offset"] = json!(value.parse::<u64>().unwrap_or_else(|_| usage())); }
            let mut destination = json!({});
            for (flag, field) in [("--to-asset", "asset"), ("--to-group", "group"), ("--to-name", "name")] {
                if let Some(value) = argument(flag) { destination[field] = json!(value); }
            }
            if destination.as_object().is_some_and(|object| !object.is_empty()) { params["destination"] = destination; }
            for (flag, field) in [("--point", "point"), ("--base", "base")] {
                if let Some(value) = argument(flag) {
                    let coordinates: Vec<f64> = value.split(',').filter_map(|part| part.trim().parse().ok()).collect();
                    if coordinates.len() != 2 || coordinates.iter().any(|number| !number.is_finite()) { usage(); }
                    params[field] = json!({ "x": coordinates[0], "y": coordinates[1] });
                }
            }
            if args.iter().any(|item| item == "--confirm") { params["confirm"] = json!(true); params["confirm_loss"] = json!(true); }
            // parts save --overwrite replaces an existing DXF part (上書き保存)
            if args.iter().any(|item| item == "--overwrite") { params["overwrite"] = json!(true); }
            if confirm_loss { params["confirm_loss"] = json!(true); }
            json!({ "op": "parts", "params": params })
        }
        Some("pack") => {
            let action = rest.first().unwrap_or_else(|| usage());
            let argument = |name: &str| args.iter().position(|item| item == name).and_then(|index| args.get(index + 1));
            let mut params = json!({ "action": action });
            for (flag, field) in [("--id", "id"), ("--group", "group"), ("--name", "name"), ("--mode", "mode"), ("--token", "token")] {
                if let Some(value) = argument(flag) { params[field] = json!(value); }
            }
            if let Some(value) = argument("--point") {
                let coordinates: Vec<f64> = value.split(',').filter_map(|part| part.trim().parse().ok()).collect();
                if coordinates.len() != 2 || coordinates.iter().any(|number| !number.is_finite()) { usage(); }
                params["point"] = json!({ "x": coordinates[0], "y": coordinates[1] });
            }
            if args.iter().any(|item| item == "--confirm") { params["confirm_replace"] = json!(true); params["confirm_loss"] = json!(true); }
            json!({ "op": "specialist_pack", "params": params })
        }
        Some("settings-capture") => json!({ "op": "settings_capture" }),
        Some("settings-prepare") => json!({ "op": "settings_prepare", "path": rest.first().unwrap_or_else(|| usage()), "mode": if args.iter().any(|item| item == "--replace") { "replace" } else { "merge" } }),
        Some("settings-commit") => json!({ "op": "settings_commit", "token": rest.first().unwrap_or_else(|| usage()), "confirm": args.iter().any(|item| item == "--confirm") }),
        Some("settings-cancel") => json!({ "op": "settings_cancel", "token": rest.first().unwrap_or_else(|| usage()) }),
        Some("settings-export") => json!({ "op": "settings_export", "path": rest.first().unwrap_or_else(|| usage()) }),
        Some("settings") => match rest.first() {
            Some(text) => json!({ "op": "settings_set", "params": serde_json::from_str::<Value>(text).unwrap_or_else(|e| { eprintln!("settings must be JSON: {e}"); std::process::exit(2) }) }),
            None => json!({ "op": "settings_get" }),
        },
        Some("view") => match rest.first() {
            Some(text) => json!({ "op": "view", "params": serde_json::from_str::<Value>(text).unwrap_or_else(|e| { eprintln!("view must be JSON: {e}"); std::process::exit(2) }) }),
            None => json!({ "op": "view" }),
        },
        Some("shot") => {
            let mut params = json!({});
            let words: Vec<&&String> = rest.iter().filter(|a| !a.starts_with("--")).collect();
            if let Some(scale) = words.get(1).and_then(|s| s.parse::<f64>().ok()) { params["scale"] = json!(scale); }
            if words.first().map(|p| p.to_lowercase().ends_with(".png")).unwrap_or(false) { params["format"] = json!("png"); }
            if rest.iter().any(|a| *a == "--window") { params["target"] = json!("window"); }
            if let Some(index) = rest.iter().position(|a| *a == "--region") {
                let parts: Vec<f64> = rest.get(index + 1).map(|s| s.split(',').filter_map(|v| v.trim().parse::<f64>().ok()).collect()).unwrap_or_default();
                if parts.len() != 4 { eprintln!("--region needs x,y,w,h"); std::process::exit(2); }
                params["region"] = json!({ "x": parts[0], "y": parts[1], "w": parts[2], "h": parts[3] });
            }
            if rest.iter().any(|a| *a == "--full") { params["full"] = json!(true); }
            json!({ "op": "screenshot", "params": params })
        }
        _ => usage(),
    }
}

fn base64_decode(text: &str) -> Vec<u8> {
    let value = |c: u8| match c { b'A'..=b'Z' => Some(c - b'A'), b'a'..=b'z' => Some(c - b'a' + 26), b'0'..=b'9' => Some(c - b'0' + 52), b'+' => Some(62), b'/' => Some(63), _ => None };
    let (mut out, mut bits, mut acc) = (Vec::new(), 0u32, 0u32);
    for c in text.bytes() {
        let Some(v) = value(c) else { continue };
        acc = (acc << 6) | v as u32;
        bits += 6;
        if bits >= 8 { bits -= 8; out.push((acc >> bits) as u8); acc &= (1 << bits) - 1; }
    }
    out
}

fn repl() {
    let stdin = std::io::stdin();
    let mut pending: Option<(String, bool, Option<u32>)> = None;
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let input = line.trim();
        if input.is_empty() { continue; }
        let cancelling = pending.as_ref().is_some_and(|(_, needs_value, _)| *needs_value && input.eq_ignore_ascii_case(":cancel"));
        let choice = match &pending {
            Some((_, true, _)) if cancelling => Some(3),
            Some((_, false, _)) => match input.parse::<u32>() {
                Ok(choice) => Some(choice),
                Err(_) => { eprintln!("Enter one of the numbered choices."); continue; }
            },
            Some((_, true, choice)) => *choice,
            None => None,
        };
        let request = match &pending {
            Some((session, needs_value, _)) => json!({ "op": "continue_recovery", "session": session, "choice": choice, "value": if *needs_value && !cancelling { Some(line.as_str()) } else { None } }),
            None if input.starts_with("parts ") => {
                let params = match serde_json::from_str::<Value>(&input[6..]) { Ok(Value::Object(object)) => Value::Object(object), _ => { eprintln!("parts expects a JSON object"); continue; } };
                json!({ "op": "parts", "params": params })
            }
            None if input.starts_with("pack ") => {
                let params = match serde_json::from_str::<Value>(&input[5..]) { Ok(Value::Object(object)) => Value::Object(object), _ => { eprintln!("pack expects a JSON object"); continue; } };
                json!({ "op": "specialist_pack", "params": params })
            }
            None => json!({ "op": "run", "code": line }),
        };
        match call("cli", request) {
            Ok(response) if response["ok"].as_bool() == Some(true) => {
                let result = &response["result"];
                match result["status"].as_str() {
                    Some("needs_choice" | "needs_value") => {
                        let Some(session) = result["session"].as_str() else { eprintln!("E_PROTOCOL: Missing recovery session"); pending = None; continue; };
                        let needs_value = result["status"].as_str() == Some("needs_value");
                        eprintln!("{}: {}", result["error"]["code"].as_str().unwrap_or("E_RECOVERY"), result["error"]["message"].as_str().unwrap_or("Action required"));
                        if let Some(options) = result["options"].as_array() {
                            for option in options { eprintln!("{} {}", option["number"], option["label"].as_str().unwrap_or("")); }
                        }
                        pending = Some((session.to_string(), needs_value, choice));
                    }
                    _ => {
                        pending = None;
                        println!("{}", serde_json::to_string_pretty(result).unwrap_or_default());
                    }
                }
            }
            Ok(response) => { pending = None; eprintln!("{}", render_error(&response)); }
            Err(message) => { eprintln!("{message}"); }
        }
        let _ = std::io::stdout().flush();
    }
}

fn main() {
    let compact = std::env::var("KOIKET_COMPACT").is_ok_and(|value| value == "1") || std::env::args().any(|item| item == "--compact");
    let args: Vec<String> = std::env::args().skip(1).filter(|item| item != "--compact").collect();
    if matches!(args.first().map(String::as_str), Some("--version" | "-V")) { println!("koiket-cli {}", env!("CARGO_PKG_VERSION")); return; }
    if args.first().map(String::as_str) == Some("repl") { repl(); return; }
    let request = build(&args);
    match call("cli", request) {
        Ok(response) => {
            if response["ok"].as_bool() == Some(true) {
                if args.first().map(String::as_str) == Some("shot") {
                    let path = args.get(1).unwrap_or_else(|| usage());
                    let bytes = base64_decode(response["result"]["data"].as_str().unwrap_or(""));
                    if bytes.is_empty() { eprintln!("no image returned"); std::process::exit(1); }
                    std::fs::write(path, &bytes).unwrap_or_else(|e| { eprintln!("cannot write {path}: {e}"); std::process::exit(2) });
                    println!("{}", json!({ "path": path, "width": response["result"]["width"], "height": response["result"]["height"], "bytes": bytes.len() }));
                    return;
                }
                let result = &response["result"];
                println!("{}", if compact { result.to_string() } else { serde_json::to_string_pretty(result).unwrap_or_default() });
            } else {
                eprintln!("{}", render_error(&response));
                std::process::exit(1);
            }
        }
        Err(message) => { eprintln!("{message}"); std::process::exit(2); }
    }
}
