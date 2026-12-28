//! # LibraryStore::Flow::Reducer::Run::Derive::Subscription_Derive: derive Subscription rows from the capabilities
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: reads the capabilities, derives
//!   `Subscription` rows from them, writes them, digests
//!   `ID|Rail|Consumer|Detail` and appends a `Reduction` row.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

/// Derive Subscription rows from the capabilities.
pub fn Fn(Store:&Path) -> Result<String, String> {

	let Capabilities = crate::Contract::Capability::Read(Store)?;

	let Rows = crate::Projection::Subscription::Derive::Fn(&Capabilities);

	crate::Projection::Subscription::Write(Store, &Rows)?;

	let Digest = Projective::File::Digest_Of::Fn(
		&Rows
			.iter()
			.map(|Each| {
				format!(
					"{}|{}|{}|{}",

					Each.ID, Each.Rail, Each.Consumer, Each.Detail
				)
			})
			.collect::<Vec<_>>()
			.join(";"),
	);

	Ok(format!(
		"derive Subscription::Derive -> {} subscription(s), \
		 reduction {:?}",
		Rows.len(),

		crate::Flow::Reduction::Append::Fn(
			Store,

			"Subscription::Derive",

			&Digest,

			&[]
		)?
	))
}

use std::path::Path;
