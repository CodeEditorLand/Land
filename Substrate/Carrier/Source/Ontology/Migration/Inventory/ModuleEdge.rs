//! # Carrier::Ontology::Migration::Inventory::ModuleEdge: typed module-graph edge view
//!
//! ## Contract
//!
//! - `Struct` is one typed module-graph edge assembled from module, import and
//!   export rows: `From` module path, `To` module path or imported/exported
//!   source, closed `Kind`, owning `Path`, edge `Name` and `Line`.
//!
//! ## Limits
//!
//! - Derived view only; assembly lives in `Inventory::Query`.

/// One typed module-graph edge.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Source module path.
	pub From: String,

	/// Target module path or imported/exported source.
	pub To: String,

	/// Closed edge kind.
	pub Kind: ModuleEdgeKind::Enum,

	/// Owning source file path.
	pub Path: String,

	/// Edge name (module name, binding name or export name).
	pub Name: String,

	/// 1-based source line.
	pub Line: u64,
}

use crate::Ontology::Migration::Inventory::ModuleEdgeKind;
