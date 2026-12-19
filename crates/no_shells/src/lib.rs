pub mod bash;
pub mod generic;
pub mod posix;
pub mod shell;
pub mod template;
pub mod zsh;

pub use shell::{Shell, detect, get};

/// Separates the arguments meant for `no` from the arguments of the command
/// that is being corrected.
pub const ARGUMENT_PLACEHOLDER: &str = "NO_ARGUMENT_PLACEHOLDER";
