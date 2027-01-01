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
pub fn Module(Module: &'static str) -> &'static str {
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
pub fn Name(Name: &str) -> Result<super::Enum::StoreShardEnum, String> {
	match Name {
		"Foundation" => Ok(super::Enum::StoreShardEnum::Foundation),

		"Contract" => Ok(super::Enum::StoreShardEnum::Contract),

		"Interface" => Ok(super::Enum::StoreShardEnum::Interface),

		"Inventory" => Ok(super::Enum::StoreShardEnum::Inventory),

		"Lifecycle" => Ok(super::Enum::StoreShardEnum::Lifecycle),

		"Projection" => Ok(super::Enum::StoreShardEnum::Projection),

		"Workflow" => Ok(super::Enum::StoreShardEnum::Workflow),

		"Runtime" => Ok(super::Enum::StoreShardEnum::Runtime),

		"Flow" => Ok(super::Enum::StoreShardEnum::Flow),

		"Build" => Ok(super::Enum::StoreShardEnum::Build),

		"Knowledge" => Ok(super::Enum::StoreShardEnum::Knowledge),

		"Upstream" => Ok(super::Enum::StoreShardEnum::Upstream),

		"Derived" => Ok(super::Enum::StoreShardEnum::Derived),

		Other => Err(format!("unknown knowledge shard `{Other}`")),
	}
}

/// Resolve the shard of one derived-knowledge kind.
pub fn Derived(
	_Kind: crate::Derived::Kind::DerivedKindEnum,
) -> super::Enum::StoreShardEnum {
	super::Enum::StoreShardEnum::Derived
}

/// Resolve the shard a family descriptor belongs to.
pub fn Family(
	Descriptor: &Tabular::Record::Descriptor::RecordDescriptor,
) -> Result<super::Enum::StoreShardEnum, String> {
	Name(&Descriptor.Shard())
		.map_err(|Why| format!("family `{}`: {Why}", Descriptor.Name()))
}
