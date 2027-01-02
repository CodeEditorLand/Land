//! # Hosted::ExtensionCompatibility::Resolver::Parse_And_Resolve: parse one raw manifest value through ExtensionManifest and resolve it

/// Parse one raw manifest value through the shared `ExtensionManifest` owner
/// and resolve it against the request.
pub fn Fn(
	Directory: &str,

	Value: &Value,

	Request: &Request,
) -> (crate::ExtensionManifest::Manifest::Struct, Compatibility) {
	let Manifest = crate::ExtensionManifest::Parse::Fn(Directory, Value);

	let Outcome = Resolve(&Manifest, Request);

	(Manifest, Outcome)
}

use serde_json::Value;

use super::Request::Struct as Request;
use super::Resolve::Fn as Resolve;

use crate::ExtensionCompatibility::Answer::Compatibility::Enum as Compatibility;
