//! # LibraryStore::Foundation::Snapshot::Emit_Load_Optional: load the emitter rows from one open of the store, returning `Ok(None)` when the store exists but has no `Active` selection row (an unseeded store)

/// Load the emitter rows from one open of the store, returning `Ok(None)` when
/// the store exists but has no `Active` selection row (an unseeded/empty
/// store).
///
/// # Errors
///
/// Returns an error when the store file is absent, cannot be opened, or a
/// table row does not decode.
pub fn Fn(Store: &Path) -> Result<Option<Emit::SnapshotEmit>, String> {
	S!(Guard(
		Store.is_file(),
		format!(
			"store absent: `{}` - nothing has published yet",
			Store.display()
		)
	));

	let Inner = Tabular::Storage::Open::Access::Read::Fn(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	let Rails = Table_Rows::Fn::<crate::Flow::Rail::Type>(
		&Read,
		Table::Structure::Flow::Rail::Const,
		"rail",
	)?;

	let Subscriptions = Table_Rows::Fn::<crate::Projection::Subscription::Type>(
		&Read,
		Table::Structure::Flow::Subscription::Const,
		"subscription",
	)?;

	let Some(Active) = Table_Rows::Fn::<crate::Contract::Selection::Type>(
		&Read,
		Table::Structure::Flow::Selection::Const,
		"selection",
	)?
	.into_iter()
	.find(|Each| Each.ID == "Active") else {
		return Ok(None);
	};

	Ok(Some(Emit::SnapshotEmit {
		Active,
		Capabilities: Table_Rows::Fn::<crate::Contract::Capability::Type>(
			&Read,
			Table::Contract::Capability::Capability::Const,
			"capability",
		)?,
		Compositions: Table_Rows::Fn::<crate::Contract::Composition::Type>(
			&Read,
			Table::Contract::Fact::Composition::Const,
			"composition",
		)?,
		Rails,
		Routes: Table_Rows::Fn::<crate::Contract::Route::Type>(
			&Read,
			Table::Structure::Record::Route::Const,
			"route",
		)?,
		Subscriptions,
	}))
}

use super::*;
