//! The rule catalog for `no`.

#![warn(missing_docs)]

pub mod registry;
pub mod rules;
pub mod support;

#[cfg(test)]
mod test_support;

pub use registry::rules;
