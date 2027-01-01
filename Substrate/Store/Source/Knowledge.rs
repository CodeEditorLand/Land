//! # LibraryStore::Knowledge: the Container/Carrier, evidence and provenance rows: containers, channels, routes, deliveries, facets, placeholders, measurements, changes, trees, adapters, candidates, tools, sessions, turns, fact kinds, mined motifs, concepts and producers
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.
//!
//! ## Categories
//!
//! - `Carrier` groups the Container/Carrier rows: `Container`,
//!   `ContainerChannel`, `ContainerRoute`, `ContainerDelivery`,
//!   `ContainerFacet`, `ContainerPlaceholder` and `ContainerMeasurement`.
//! - `Evidence` groups the evidence declarations: `Candidate`, `Concept`,
//!   `FactKind` and `Mined`.
//! - `Provenance` groups the provenance rows: `Adapter`, `Change`,
//!   `ProducedBy`, `Session`, `Tool`, `Tree` and `Turn`.
//!
//! All categories are public and re-exported at this root, so every original
//! path (`Knowledge::<Child>`) remains valid.

pub mod Carrier;

pub mod Evidence;

pub mod Provenance;

pub use Carrier::*;

pub use Evidence::*;

pub use Provenance::*;
