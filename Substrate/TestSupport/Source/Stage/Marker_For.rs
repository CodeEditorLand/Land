//! # TestSupport::Stage::Marker_For: read one recorded stage marker
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Namespace>, <Name>) -> Option<(Identity, Marker)>` finds the
//!   manager entry for that namespace/name, decodes its `Marker` payload and
//!   rebuilds the identity from the entry key and marker generator.
//!
//! ## Limits
//!
//! - Read-only; an absent or undecodable entry is `None`.

/// Read the recorded marker and rebuilt identity for one stage slot.
pub fn Fn(
	Root: &Path,

	Namespace: &str,

	Name: &str,
) -> Option<(Identity, Marker)> {
	let Manager = Manager_Of(Root);

	let Entry = Manager
		.Entries()
		.into_iter()
		.find(|Each| Each.Namespace == Namespace && Each.Name == Name)?;

	let Marker: Marker = serde_json::from_value(Entry.Payload).ok()?;

	let Identity =
		Identity::New(&Entry.Namespace, &Entry.Name, &Marker.Generator)
			.With_Input(&Marker.Input_Digest)
			.With_Configuration(&Marker.Configuration_Digest);

	Some((Identity, Marker))
}

use std::path::Path;

use Hosted::Stage::Cache::{Identity, Manager_Of, Marker};
