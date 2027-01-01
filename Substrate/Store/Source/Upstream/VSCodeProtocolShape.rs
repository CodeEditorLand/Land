//! # LibraryStore::Upstream::VSCodeProtocolShape: parsed `extHost.protocol.ts` shapes
//!
//! ## Contract
//!
//! - `VSCodeProtocolShape` rows MUST record one parsed `*Shape` interface:
//!   `Name`, its `Extends` heritage interface names in source order, and its
//!   `Methods` names in source order.
//! - The row key MUST be `Name`.
//! - A row without a name MUST be refused.
//!
//! ## Limits
//!
//! - Method signatures live in `VSCodeProtocolMethod` rows keyed by
//!   `OwnerKind@Owner@Method`; heritage names are source-spelled `extends` type
//!   names, so imported bases without a shape row expand to no methods.

Family! {

	VSCodeProtocolShape,

	Schema: "Land.Knowledge.VSCodeProtocolShape/dev",

	Table: Tabular::Storage::Table::Upstream::VSCodeProtocolShape::Const,

	Title: "VSCodeProtocolShapes",

	Projection: "vscodeProtocolShapes",

	Key_Mode: Summary,

	Field {
		/// Shape interface name (`MainThreadAuthenticationShape`).
		Name: String,

		/// `extends` heritage interface names of the shape, in source order.
		#[serde(default)]
		Extends: Vec<String>,

		/// `$` method names of the shape, in source order.
		#[serde(default)]
		Methods: Vec<String>,
	},

	Key: |Each: &Type| Each.Name.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Name.is_empty() {
			return Err(String::from("a protocol shape needs a name"));
		}

		Ok(())
	},

	Message: "every protocol shape names its method names",
}

use std::path::Path;

use Tabular::Storage::Table;
