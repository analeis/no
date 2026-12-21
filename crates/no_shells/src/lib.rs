#![warn(missing_docs)]

//! Shell integration for `no`: detection, quoting, history and generated scripts.

/// Bash integration.
pub mod bash;
/// Fish integration.
pub mod fish;
/// Fallback for shells without a dedicated implementation.
pub mod generic;
pub mod keys;
/// POSIX command splitting shared by the shells.
pub mod posix;
/// Shell detection, history and the [`Shell`] re-export.
pub mod shell;
/// Placeholder rendering for shell templates.
pub mod template;
/// Zsh integration.
pub mod zsh;

pub use shell::{Integration, Shell, detect, get, home_dir, read_history, read_history_from};

/// Separates the arguments meant for `no` from the arguments of the command
/// that is being corrected.
pub const ARGUMENT_PLACEHOLDER: &str = "NO_ARGUMENT_PLACEHOLDER";
