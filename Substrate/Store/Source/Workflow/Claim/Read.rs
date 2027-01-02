//! # LibraryStore::Workflow::Claim::Read: every claim one Element holds, sorted by key

/// Every claim one Element holds, sorted by key.
pub fn Fn(Store: &Path, Element: &str) -> Result<Vec<WorkflowClaim>, String> {
	S!(Guard(
		Store.is_file(),
		format!(
			"store absent: `{}` - nothing has published yet",
			Store.display()
		)
	));

	let Inner = Tabular::Storage::Open::Access::Read::Fn(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	let mut Out: Vec<WorkflowClaim> = Tabular::Storage::Row::Parse::Fn(
		Tabular::Storage::Row::Bytes::Fn(
			&Read,
			Table::Structure::Record::Claim::Const,
		)?,
		|Key, Bytes| {
			S!(Spanned(
				crate::Foundation::Family::Codec::Decode(Bytes),
				"claim `{}`: {}",
				Key
			))
		},
	)?;

	// The parse cannot filter: the element is a field of the record, so the
	// rows of another element are dropped after they are read.
	Out.retain(|Each| Each.Element == Element);

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}

use super::*;
