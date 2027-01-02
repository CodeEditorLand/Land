//! # LibraryStore::Foundation::Snapshot::Load_Inner: load the foundation snapshot's artefacts, claims and services from one read scope

pub(super) fn Fn(Store: &Path) -> Result<FoundationSnapshotType, String> {
	S!(Guard(
		Store.is_file(),
		format!(
			"store absent: `{}` - nothing has published yet",
			Store.display()
		)
	));

	let Scope = crate::Foundation::Family::Snapshot::Read_Scope::Enter(Store)?;

	let Services: Vec<Service::Type> = Tabular::Storage::Row::Parse::Fn(
		crate::Foundation::Family::Snapshot::Rows(
			Store,
			Table::Contract::Service::Service::Const,
		)?,
		|Key, Bytes| {
			S!(Spanned(
				crate::Foundation::Family::Codec::Decode(Bytes),
				"service `{}`: {}",
				Key
			))
		},
	)?;

	let Claims: Vec<Claim::WorkflowClaim> = Tabular::Storage::Row::Parse::Fn(
		crate::Foundation::Family::Snapshot::Rows(
			Store,
			Table::Structure::Record::Claim::Const,
		)?,
		|Key, Bytes| {
			crate::Foundation::Family::Codec::Decode(Bytes)
				.map_err(|Problem| format!("claim `{}`: {Problem}", Key))
		},
	)?;

	let Loaded = FoundationSnapshotType {
		Artefacts: Ask::Row::Parse_Rows(
			crate::Foundation::Family::Snapshot::Rows(
				Store,
				Table::Structure::Record::Artefact::Const,
			)?,
		)?,

		Claims,

		Services,
	};

	drop(Scope);

	Ok(Loaded)
}

use super::*;
