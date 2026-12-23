#![warn(missing_docs)]

//! The rule catalog for `no`.

/// User rules written in TOML.
pub mod declarative;
pub mod registry;
pub mod rules;
pub mod support;

#[cfg(test)]
mod test_support;

pub use registry::rules;
