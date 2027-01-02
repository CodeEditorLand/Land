//! # LibraryStore::Flow::Reducer::Run_Lifecycle_With: dispatch the `Lifecycle: Which` reducers with the phase's context rules: `Owner` is the store's identity and `Connection` the connection id for connected phases

/// Dispatch the `Lifecycle: Which` reducers with the phase's context rules:
/// `Owner` is the store's own identity, `Connection` the connection id for
/// `Connected`/`Disconnected`.
pub fn Fn(
	Store: &Path,

	Which: &str,

	Owner: &str,

	Connection: &str,
) -> Result<Vec<(String, String)>, String> {
	let Rows = With_Lifecycle::Fn(Store, Which)?;

	if Rows.is_empty() {
		return Ok(Vec::new());
	}

	crate::Foundation::Family::Txn::Fn(Store, || {
		let mut Ran: Vec<(String, String)> = Vec::new();

		for Each in &Rows {
			let Outcome = Operational::Context::With::Fn(
				Operational::Context::For_Lifecycle::Fn(
					Which, Owner, Connection,
				),
				|| Run(Store, &Each.ID),
			)?;

			Ran.push((Each.ID.clone(), Outcome));
		}

		Ok(Ran)
	})
}

use super::*;
