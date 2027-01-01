//! # LibraryStore::Upstream::VSCodeProtocolMethod: parsed shape method signatures
//!
//! ## Contract
//!
//! - `VSCodeProtocolMethod` rows MUST record one parsed `*Shape` method
//!   signature: owner shape, owner kind, method name, canonical channel,
//!   parameters, referenced type names, return text and flags.
//! - The row key MUST be `OwnerKind@Owner@Method`.
//! - A row without an owner, owner kind or method name MUST be refused.
//!
//! ## Limits
//!
//! - Channel methods are the shape method rows of the channel's shape; the
//!   canonical `Channel` field comes from `protocol.shapes` (the inventory
//!   signature view names the shape itself).

/// One parsed parameter of a protocol shape method.
#[derive(
	Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
#[serde(default)]
pub struct VSCodeProtocolParam {
	pub Name: String,

	pub Type: String,

	pub Optional: bool,

	pub Rest: bool,
}

Family! {

	VSCodeProtocolMethod,

	Schema: "Land.Knowledge.VSCodeProtocolMethod/dev",

	Table: Tabular::Storage::Table::Upstream::VSCodeProtocolMethod::Const,

	Title: "VSCodeProtocolMethods",

	Projection: "vscodeProtocolMethods",

	Key_Mode: Summary,

	Field {
		/// Shape interface name that declares the method.
		Owner: String,

		/// `Shape` for shape-owned methods (`Channel` reserved for future
		/// channel-only declarations).
		OwnerKind: String,

		/// Host method name (`$...`).
		Method: String,

		/// Canonical host channel identifier, or the shape name for shapes
		/// without a `MainThread` channel.
		#[serde(default)]
		Channel: String,

		#[serde(default)]
		Params: Vec<VSCodeProtocolParam>,

		#[serde(default)]
		ParamTypes: Vec<String>,

		#[serde(default)]
		Return: String,

		#[serde(default)]
		ReturnNames: Vec<String>,

		#[serde(default)]
		ReturnOptionalThenable: bool,

		#[serde(default)]
		ReturnVoid: bool,

		#[serde(default)]
		TypeParams: Vec<String>,

		#[serde(default)]
		Event: bool,

		#[serde(default)]
		Register: bool,
	},

	Key: |Each: &Type| {
		format!("{}@{}@{}", Each.OwnerKind, Each.Owner, Each.Method)
	},

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Owner.is_empty()
			|| Each.OwnerKind.is_empty()
			|| Each.Method.is_empty()
		{
			return Err(String::from(
				"a protocol method needs an owner, owner kind and method name",
			));
		}

		Ok(())
	},

	Message: "every protocol method names its owner shape, method, channel and typed signature",
}

use std::path::Path;

use Tabular::Storage::Table;
