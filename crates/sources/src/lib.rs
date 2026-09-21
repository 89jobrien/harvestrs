//! Provides the built-in facets, memory, Git, Obsidian, and Pieces source adapters.

pub mod facets;
pub use facets::FacetsSource;

pub mod memory;
pub use memory::MemorySource;

pub mod git;
pub use git::GitSource;

pub mod obsidian;
pub use obsidian::ObsidianSource;

pub mod pieces;
pub use pieces::PiecesSource;
