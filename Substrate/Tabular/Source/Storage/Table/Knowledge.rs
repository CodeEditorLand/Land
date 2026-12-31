//! # Tabular::Storage::Table::Knowledge: Knowledge Container/Carrier table definitions
//!
//! ## Contract
//!
//! - Each child `Const` MUST be a `TableDefinition<'static, &'static str,
//!   &'static [u8]>`; names are compile-time constants.
//!
//! ## Limits
//!
//! - Definitions only; readers and writers live in their owners.

pub mod Container;

pub mod ContainerChannel;

pub mod ContainerDelivery;

pub mod ContainerFacet;

pub mod ContainerMeasurement;

pub mod ContainerPlaceholder;

pub mod ContainerRoute;
