//! Shared helpers for the rule catalog.

pub mod apps;
pub mod commands;
pub mod difflib;
pub mod git;
pub mod history;
pub mod paths;
pub mod privileges;

pub use apps::is_app;
pub use commands::{get_all_matched_commands, replace_argument, replace_command};
pub use difflib::{get_close_matches, get_closest, ratio};
pub use history::{get_all_executables, get_valid_history_without_current};
pub use paths::expanduser;
pub use privileges::{restore_sudo, strip_sudo};
