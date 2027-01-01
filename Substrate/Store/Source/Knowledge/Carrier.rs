//! # LibraryStore::Knowledge::Carrier: the persisted Container/Carrier rows
//!
//! ## Contract
//!
//! - `Container` MUST persist one universal `Container<Subject: Kind>` row:
//!   identity, subject kind, every canonical slot, closed status, facet
//!   references, provenance and optional source digest.
//! - `ContainerChannel`, `ContainerRoute` and `ContainerDelivery` MUST persist
//!   the core transport model: a Channel and its NoticeChannelRoute and
//!   NoticeChannelDelivery projections.
//! - `ContainerFacet` MUST persist one canonical FacetRow keyed by the closed
//!   NoticeFacet family; `ContainerPlaceholder` MUST persist one typed
//!   Placeholder hole with its closed PlaceholderState.
//! - `ContainerMeasurement` MUST persist one Container-typed measurement with a
//!   closed ContainerDimension and the single unit `C`.
//! - Every row is declared through `Family!`; no parallel table or cache
//!   exists.
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract, validation and rows.

#[path = "Carrier/Audit.rs"]
pub mod Audit;

#[path = "Carrier/Container.rs"]
pub mod Container;

#[path = "Carrier/ContainerChannel.rs"]
pub mod ContainerChannel;

#[path = "Carrier/ContainerDelivery.rs"]
pub mod ContainerDelivery;

#[path = "Carrier/ContainerFacet.rs"]
pub mod ContainerFacet;

#[path = "Carrier/ContainerMeasurement.rs"]
pub mod ContainerMeasurement;

#[path = "Carrier/ContainerPlaceholder.rs"]
pub mod ContainerPlaceholder;

#[path = "Carrier/ContainerRoute.rs"]
pub mod ContainerRoute;

#[path = "Carrier/Project.rs"]
pub mod Project;
