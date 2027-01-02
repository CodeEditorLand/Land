//! # Hosted::ExtensionCompatibility::VSIX::Manifest_Facts: read and validate the VSIX identity fields from one manifest value

/// Read and validate the VSIX identity fields (`publisher`, `name`, `version`)
/// from one manifest value.
pub fn Fn(Manifest: &Value) -> Result<ManifestFacts, Refusal> {
	let Publisher = Manifest
		.get("publisher")
		.and_then(Value::as_str)
		.filter(|Each| !Each.is_empty())
		.ok_or(Refusal::ManifestFieldMissing { Field: "publisher" })?
		.to_string();

	let Name = Manifest
		.get("name")
		.and_then(Value::as_str)
		.filter(|Each| !Each.is_empty())
		.ok_or(Refusal::ManifestFieldMissing { Field: "name" })?
		.to_string();

	let Version = Manifest
		.get("version")
		.and_then(Value::as_str)
		.filter(|Each| !Each.is_empty())
		.ok_or(Refusal::ManifestFieldMissing { Field: "version" })?
		.to_string();

	Validate_Field("publisher", &Publisher)?;

	Validate_Field("name", &Name)?;

	Validate_Field("version", &Version)?;

	Ok(ManifestFacts { Publisher, Name, Version })
}

use serde_json::Value;

use super::ManifestFacts::Struct as ManifestFacts;
use super::Validate_Field::Fn as Validate_Field;

use crate::ExtensionCompatibility::Answer::Refusal::Enum as Refusal;
