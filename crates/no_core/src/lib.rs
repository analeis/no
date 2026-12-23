#![warn(missing_docs)]

//! Core types, configuration and the rule pipeline for `no`.

/// The command that failed and its parsed parts.
pub mod command;
/// Configuration loaded from TOML and the environment.
pub mod config;
/// The context a rule receives.
pub mod context;
/// A suggested correction.
pub mod correction;
/// File system facts available to rules.
pub mod files;
/// Command history available to rules.
pub mod history;
/// Path helpers.
pub mod paths;
/// Rule evaluation and correction ordering.
pub mod pipeline;
/// Rule definitions and their function types.
pub mod rule;
/// Shell behavior shared by the implementations.
pub mod shell;
/// Validation of corrections before they are shown.
pub mod validation;

pub use command::Command;
pub use config::Config;
pub use context::{Context, Probes, Resolver};
pub use correction::{Confidence, Correction};
pub use files::Files;
pub use history::{History, HistoryCache};
pub use rule::{Rule, RuleDef};
pub use shell::Shell;

#[cfg(any(test, feature = "testing"))]
pub mod test_support;
