pub mod bash;
pub mod fish;
pub mod generic;
pub mod posix;
pub mod shell;
pub mod template;
pub mod zsh;

pub use shell::{Shell, detect, get, home_dir, read_history, read_history_from};

/// Separates the arguments meant for `no` from the arguments of the command
/// that is being corrected.
pub const ARGUMENT_PLACEHOLDER: &str = "NO_ARGUMENT_PLACEHOLDER";
