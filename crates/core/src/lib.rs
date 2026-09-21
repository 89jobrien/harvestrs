//! Provides shared source abstractions, harvested item types, and errors.

pub mod error;
pub mod source;
pub mod types;

pub use error::HarvestError;
pub use source::Source;
pub use types::{ContentHash, HarvestedItem, SourceId};
