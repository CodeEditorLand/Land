//! # LibraryStore::Upstream::VSCodeProtocolInventory: protocol inventory counts and shape index
//!
//! ## Contract
//!
//! - `VSCodeProtocolInventory` rows MUST record the parsed protocol inventory:
//!   the plain shape count, shape names in source order, shape method-name
//!   lists in source order, and the `$`/register/proxy identifier counts.
//! - The row key MUST be `protocol`.
//! - A row with an empty key MUST be refused.
//!
//! ## Limits
//!
//! - `ShapeSignatures` and `ProxyOrder` are derived from the shape, method and
//!   proxy-order rows on read; they are not duplicated here.

Family! {

	VSCodeProtocolInventory,

	Schema: "Land.Knowledge.VSCodeProtocolInventory/dev",

	Table: Tabular::Storage::Table::Upstream::VSCodeProtocolInventory::Const,

	Title: "VSCodeProtocolInventories",

	Projection: "vscodeProtocolInventory",

	Key_Mode: Summary,

	Field {
		/// Stable key (`protocol`).
		Key: String,

		/// Number of plain `*Shape` interfaces.
		#[serde(default)]
		Shapes: usize,

		/// Plain `*Shape` interface names, in source order.
		#[serde(default)]
		ShapeNames: Vec<String>,

		/// Shape interface name -> `$` method names, in source order.
		#[serde(default)]
		ShapeMethods: BBTreeMap<String, Vec<String>>,

		/// `$` method signatures inside those interfaces.
		#[serde(default)]
		DollarMethods: usize,

		/// `$register*` method signatures inside those interfaces.
		#[serde(default)]
		RegisterMethods: usize,

		/// `createProxyIdentifier(...)` calls anywhere in the program.
		#[serde(default)]
		ProxyIdentifiers: usize,
	},

	Key: |Each: &Type| Each.Key.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Key.is_empty() {
			return Err(String::from("a protocol inventory row needs a key"));
		}

		Ok(())
	},

	Message: "every protocol inventory row names its key, shape index and counts",
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use Tabular::Storage::Table;
