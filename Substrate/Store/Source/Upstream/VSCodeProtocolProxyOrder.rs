//! # LibraryStore::Upstream::VSCodeProtocolProxyOrder: the MainContext proxy order
//!
//! ## Contract
//!
//! - `VSCodeProtocolProxyOrder` rows MUST record one `MainContext` proxy shape
//!   in declaration order: the zero-based `Index` and the shape `Name`.
//! - The row key MUST be `{Index:04}@{Name}`.
//! - A row without a name MUST be refused.
//!
//! ## Limits
//!
//! - Runtime numeric channel ids are 1-based indexes into this order.

Family! {

	VSCodeProtocolProxyOrder,

	Schema: "Land.Knowledge.VSCodeProtocolProxyOrder/dev",

	Table: Tabular::Storage::Table::Upstream::VSCodeProtocolProxyOrder::Const,

	Title: "VSCodeProtocolProxyOrders",

	Projection: "vscodeProtocolProxyOrders",

	Key_Mode: Summary,

	Field {
		/// Zero-based declaration index.
		Index: u32,

		/// Shape interface name.
		Name: String,
	},

	Key: |Each: &Type| format!("{:04}@{}", Each.Index, Each.Name),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Name.is_empty() {
			return Err(String::from("a protocol proxy order row needs a name"));
		}

		Ok(())
	},

	Message: "every protocol proxy order row names its index and shape",
}

use std::path::Path;

use Tabular::Storage::Table;
