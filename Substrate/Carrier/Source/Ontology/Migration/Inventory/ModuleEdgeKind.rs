//! # Carrier::Ontology::Migration::Inventory::ModuleEdgeKind: closed module-graph edge label
//!
//! ## Contract
//!
//! - `Enum` is the closed module-graph edge label: `Child` (module
//!   declaration), `Import` (import binding) or `Export` (export); default
//!   `Child`.
//!
//! ## Limits
//!
//! - Label only; module graph edges are assembled by `Inventory::Query`.

crate::Define_Closed_Enum!(Enum, Default = Child, Child, Import, Export);
