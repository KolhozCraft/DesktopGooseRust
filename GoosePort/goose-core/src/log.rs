use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::sync::Mutex;

static FILE: Mutex<Option<File>> = Mutex::new(None);

pub fn init(base_dir: &Path) {
    if let Ok(f) = OpenOptions::new().create(true).write(true).truncate(true).open(base_dir.join("goose.log")) {
        *FILE.lock().unwrap() = Some(f);
    }
}

pub fn write(level: i32, msg: &str) {
    let tag = match level { 0 => "INFO", 1 => "WARN", _ => "ERROR" };
    if let Ok(mut g) = FILE.lock() {
        if let Some(f) = g.as_mut() {
            let _ = writeln!(f, "[{tag}] {msg}");
        }
    }
}
