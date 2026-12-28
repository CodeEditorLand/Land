//! # LibraryStore::Knowledge: the evidence and provenance rows: changes, trees, adapters, candidates, tools, sessions, turns, fact kinds, mined motifs, concepts and producers
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.
//!
//! ## Categories
//!
//! - `Evidence` groups the evidence declarations: `Candidate`, `Concept`,
//!   `FactKind` and `Mined`.
//! - `Provenance` groups the provenance rows: `Adapter`, `Change`,
//!   `ProducedBy`, `Session`, `Tool`, `Tree` and `Turn`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Knowledge::<Child>`) remains valid.

pub mod Evidence;

pub mod Provenance;

pub use Evidence::*;

pub use Provenance::*;
