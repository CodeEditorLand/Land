//! # LibraryStore::Shard::Of: resolve a shard from its name or a family module
//!
//! ## Contract
//!
//! - `Module(<module path>)` maps the second `::` segment of a Store family
//!   declaration module (`LibraryStore::Upstream::Constant`) to the canonical
//!   shard name; an unknown segment is `"Unknown"` and `Family` refuses it.
//! - `Name(<shard name>)` resolves one canonical shard name to its typed
//!   variant and refuses any other name.
//! - `Family(<descriptor>)` resolves the shard carried by the descriptor.
//! - `Derived(<kind>)` maps every derived-knowledge kind to the `Derived`
//!   shard, so a `Target/Knowledge.redb#Derived<Kind>` selector resolves to a
//!   typed shard without a second table.
//!
//! ## Limits
//!
//! - Pure mapping; no store access and no second registry.

/// The canonical shard name for a family's declaration module path.
pub fn Module(Module:&'static str) -> &'static str {
	let Some(Domain) = Module.split("::").nth(1) else {
		return "Unknown";
	};

	match Domain {
		"Foundation" => "Foundation",

		"Contract" => "Contract",

		"Interface" => "Interface",

		"Inventory" => "Inventory",

		"Lifecycle" => "Lifecycle",

		"Projection" => "Projection",

		"Workflow" => "Workflow",

		"Runtime" => "Runtime",

		"Flow" => "Flow",

		"Build" => "Build",

		"Knowledge" => "Knowledge",

		"Upstream" => "Upstream",

		"Derived" => "Derived",

		_ => "Unknown",
	}
}

/// Resolve one canonical shard name to its typed variant.
pub fn Name(Name:&str) -> Result<super::Enum::Enum, String> {
	match Name {
		"Foundation" => Ok(super::Enum::Enum::Foundation),

		"Contract" => Ok(super::Enum::Enum::Contract),

		"Interface" => Ok(super::Enum::Enum::Interface),

		"Inventory" => Ok(super::Enum::Enum::Inventory),

		"Lifecycle" => Ok(super::Enum::Enum::Lifecycle),

		"Projection" => Ok(super::Enum::Enum::Projection),

		"Workflow" => Ok(super::Enum::Enum::Workflow),

		"Runtime" => Ok(super::Enum::Enum::Runtime),

		"Flow" => Ok(super::Enum::Enum::Flow),

		"Build" => Ok(super::Enum::Enum::Build),

		"Knowledge" => Ok(super::Enum::Enum::Knowledge),

		"Upstream" => Ok(super::Enum::Enum::Upstream),

		"Derived" => Ok(super::Enum::Enum::Derived),

		Other => Err(format!("unknown knowledge shard `{Other}`")),
	}
}

/// Resolve the shard of one derived-knowledge kind.
pub fn Derived(_Kind:crate::Derived::Kind::Enum) -> super::Enum::Enum {
	super::Enum::Enum::Derived
}

/// Resolve the shard a family descriptor belongs to.
pub fn Family(
	Descriptor:&Tabular::Record::Descriptor::Struct,
) -> Result<super::Enum::Enum, String> {
	Name(Descriptor.Shard)
		.map_err(|Why| format!("family `{}`: {Why}", Descriptor.Name))
}
