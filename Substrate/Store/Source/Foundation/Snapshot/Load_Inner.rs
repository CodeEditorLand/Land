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

	let Services:Vec<Service::Type> = Tabular::Storage::Row::Parse::Fn(
		Tabular::Storage::Row::Bytes::Fn(
			&Read,

			Table::Contract::Service::Service::Const,
		)?,

		|Key, Bytes| {
			S!(Spanned(serde_json::from_slice(Bytes), "service `{}`: {}", Key))
		},
	)?;

	let Claims:Vec<Claim::Type> = Tabular::Storage::Row::Parse::Fn(
		Tabular::Storage::Row::Bytes::Fn(
			&Read,

			Table::Structure::Record::Claim::Const,
		)?,

		|Key, Bytes| {
			serde_json::from_slice(Bytes)
				.map_err(|Problem| format!("claim `{}`: {Problem}", Key))
		},
	)?;

	Ok(Type { Artefacts:Ask::Row::Fn(&Read)?, Claims, Services })
}

use super::*;
