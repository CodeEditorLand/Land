//! # LibraryStore::Foundation::Snapshot::Load_Inner

pub(super) fn Fn(Store:&Path) -> Result<Type, String> {
	S!(Guard(
		Store.is_file(),
		format!(
			"store absent: `{}` - nothing has published yet",
			Store.display()
		)
	));

	let Inner = Tabular::Storage::Open::Access::Read::Fn(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	let Row = Tabular::Storage::Row::Bytes::Fn(&Read, Table::Contract::Service::Service::Const)?;

	let Services:Vec<Service::Type> =
		Tabular::Storage::Row::Parse::Fn(Row, |Key, Bytes| {
			S!(Spanned(serde_json::from_slice(Bytes), "service `{}`: {}", Key))
		})?;

	let Row = Tabular::Storage::Row::Bytes::Fn(&Read, Table::Structure::Record::Claim::Const)?;

	let Claims:Vec<Claim::Type> = Tabular::Storage::Row::Parse::Fn(Row, |Key, Bytes| {
		serde_json::from_slice(Bytes)
			.map_err(|Problem| format!("claim `{}`: {Problem}", Key))
	})?;

	let Artefacts = Ask::Row::Fn(&Read)?;

	Ok(Type { Artefacts, Claims, Services })
}

use super::*;
