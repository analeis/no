#![allow(dead_code)]

pub mod bash;
pub mod fish;
pub mod zsh;

use std::path::Path;
use std::process::Command;
use std::time::Duration;

pub fn wait_for(path: &Path) {
    for _ in 0..50 {
        if path.exists() {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

pub fn supported() -> bool {
    let Ok(output) = Command::new("fish").arg("--version").output() else {
        return false;
    };
    let text = String::from_utf8_lossy(&output.stdout);
    let version = text.split_whitespace().last().unwrap_or_default();
    let mut parts = version.split('.');
    let major: u32 = parts.next().and_then(|part| part.parse().ok()).unwrap_or(0);
    let minor: u32 = parts.next().and_then(|part| part.parse().ok()).unwrap_or(0);
    major > 4 || (major == 4 && minor >= 9)
}
