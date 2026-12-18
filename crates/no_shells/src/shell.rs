pub use no_core::Shell;

use crate::bash::Bash;
use crate::generic::Generic;
use crate::zsh::Zsh;

/// Returns the shell for `name`, when it is supported.
#[must_use]
pub fn get(name: &str) -> Option<Box<dyn Shell>> {
    match name {
        "bash" => Some(Box::new(Bash)),
        "zsh" => Some(Box::new(Zsh)),
        _ => None,
    }
}

/// Detects the current shell from `NO_SHELL` or `SHELL`, falling back to a
/// generic implementation.
#[must_use]
pub fn detect() -> Box<dyn Shell> {
    let name = std::env::var("NO_SHELL")
        .ok()
        .or_else(|| {
            std::env::var("SHELL")
                .ok()
                .and_then(|path| path.rsplit('/').next().map(String::from))
        })
        .unwrap_or_else(|| String::from("bash"));

    get(&name).unwrap_or_else(|| Box::new(Generic))
}
