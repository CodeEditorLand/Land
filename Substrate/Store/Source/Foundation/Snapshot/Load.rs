//! # LibraryStore::Foundation::Snapshot::Load: load the snapshot from one open of the store

/// Load the snapshot from one open of the store.
pub fn Fn(Store: &Path) -> Result<FoundationSnapshotType, String> {
	#[cfg(debug_assertions)]
	let Started = Console::Telemetry::Emit::Timestamp::Fn();

	let Outcome = Load_Inner::Fn(Store);

	#[cfg(debug_assertions)]
	{
		let Path_Attr = Store.display().to_string();

		let (ServicesAttr, ClaimsAttr, ArtefactsAttr) = match &Outcome {
			Ok(Snap) => {
				(
					Snap.Services.len().to_string(),
					Snap.Claims.len().to_string(),
					Snap.Artefacts.len().to_string(),
				)
			},

			Err(_) => (String::from("0"), String::from("0"), String::from("0")),
		};

		Console::Telemetry::Emit::Traces::Span::Fn(
			"store.snapshot.load",
			"store",
			Started,
			Console::Telemetry::Emit::Timestamp::Fn(),
			&[
				("store.path", Path_Attr.as_str()),
				("store.services", ServicesAttr.as_str()),
				("store.claims", ClaimsAttr.as_str()),
				("store.artefacts", ArtefactsAttr.as_str()),
			],
			Outcome.as_ref().err().map(|Each| Each.as_str()),
		);
	}

	Outcome
}

use super::*;
