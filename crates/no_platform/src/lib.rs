#![warn(missing_docs)]

//! Process, terminal and output handling for `no`.

/// Capturing a command output with a timeout.
pub mod capture;
/// Enumerating executable names on the search path.
pub mod executables;
/// Reading output from terminal multiplexers.
pub mod multiplexer;
/// The output source chain.
pub mod output;

pub use capture::{capture, capture_with_env};
pub use executables::{executables, executables_in};
pub use multiplexer::{MultiplexerSource, parse_pane};
pub use output::{
    CommandPolicy, OutputChain, OutputRequest, OutputSource, Provided, Rerun, Timeouts,
};
