//! Runs without a window. Reads one JSON object per line: {"setup":{..}} {"params":{..}} {"tone":["speaker",4]}
//! {"show":true} {"quit":true}. For tests and for servers.
use std::io::BufRead;
use sweetspot_core::rack::Tone;
use sweetspot_sys::System;

fn main() {
    if sweetspot_sys::guard() {
        return;
    }
    let sys = System::new();
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&line) else {
            eprintln!("not JSON: {line}");
            continue;
        };
        if let Some(s) = v.get("setup") {
            match serde_json::from_value(s.clone()) {
                Ok(s) => sys.apply(s),
                Err(e) => eprintln!("{e}"),
            }
        }
        if let Some(p) = v.get("params") {
            match serde_json::from_value(p.clone()) {
                Ok(p) => sys.set(p),
                Err(e) => eprintln!("{e}"),
            }
        }
        if let Some(t) = v.get("tone") {
            let c = t.get(1).and_then(|c| c.as_u64()).unwrap_or(0) as usize;
            sys.tone(match t.get(0).and_then(|k| k.as_str()) {
                Some("speaker") => Some(Tone::Speaker(c)),
                Some("source") => Some(Tone::Source(c)),
                _ => None,
            });
        }
        if v.get("show").is_some() {
            println!("{}", serde_json::to_string(&sys.snapshot()).unwrap_or_default());
            println!("{:?}", sys.status());
        }
        if v.get("quit").is_some() {
            break;
        }
    }
    sys.shut();
}
