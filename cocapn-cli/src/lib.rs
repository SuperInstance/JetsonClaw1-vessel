//! Cocapn Fleet CLI Theme — The Abyssal Terminal
//!
//! Consistent output formatting for fleet tools.
//! Cyan tags and a set of colour constants.
//! Standardized `[TAG  ]` prefix format for agent-parseable output.

pub mod format;
pub mod theme;
pub mod tide;

pub use format::*;
pub use theme::*;
pub use tide::*;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
