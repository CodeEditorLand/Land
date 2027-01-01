//! # Syntactic::TypeScript::Emit::JSON: serialized JSON

/// Serialize one value as JSON through `serde_json`.
///
/// # Errors
///
/// Returns `Fault::Serialize` when the serializer refuses the value.
pub fn Fn<T: Serialize>(Value: &T) -> Result<String, Fault> {
	serde_json::to_string(Value)
		.map_err(|Each| Fault::Serialize(Each.to_string()))
}

use serde::Serialize;

use crate::TypeScript::Emit::Fault::EmitFaultEnum as Fault;
