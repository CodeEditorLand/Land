//! # LibraryStore::Shard::Manifest::Read: read one shard's sealed manifest row, or `None` when it is absent

/// Read one shard's sealed manifest row, or `None` when it is absent.
pub fn Fn(
	Store: &Path,

	Shard: super::super::Enum::StoreShardEnum,
) -> Result<Option<super::ShardManifest>, String> {
	let Key = super::Key::Fn(Shard);

	let Some(Bytes) =
		crate::Foundation::Family::Read_Metadata::Fn(Store, &Key)?
	else {
		return Ok(None);
	};

	let Value: serde_json::Value = crate::Foundation::Metadata::Decode(&Bytes)
		.map_err(|Why| format!("{Key}: {Why}"))?;

	let Digest = Value
		.get("Digest")
		.and_then(serde_json::Value::as_str)
		.ok_or_else(|| format!("{Key}: missing Digest"))?
		.to_string();

	Ok(Some(super::ShardManifest {
		Shard: Value
			.get("Shard")
			.and_then(serde_json::Value::as_str)
			.unwrap_or("")
			.to_string(),

		Digest,

		Families: Value
			.get("Families")
			.and_then(serde_json::Value::as_u64)
			.unwrap_or(0) as usize,

		Schema: Value
			.get("Schema")
			.and_then(serde_json::Value::as_str)
			.unwrap_or("")
			.to_string(),
	}))
}

use std::path::Path;
