//! # LibraryStore::Flow::Reducer::Run::Reduce::Rail_Reduce: reduce rails for the active selection and record touches
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: reads the active selection,
//!   capabilities, compositions, routes and existing rails, runs
//!   `Rail::Reduce`, writes rails and touches, digests `ID=State` parts and
//!   appends a `Reduction` row with the touch keys.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

/// Reduce rails for the active selection and record touches.
pub fn Fn(Store:&Path) -> Result<String, String> {

	let Active = crate::Contract::Selection::Active::Fn(Store)?;

	let Capabilities = crate::Contract::Capability::Read(Store)?;

	let Compositions = crate::Contract::Composition::Read(Store)?;

	let Routes = crate::Contract::Route::Read(Store)?;

	let Existing = S!(crate::Flow::Rail::Read(Store) |> Default);

	let (Rails, Touches) = crate::Flow::Rail::Reduce::Fn(
		&Capabilities,

		&Compositions,

		&Routes,

		&Active.Composition,

		&Existing,
	)?;

	crate::Flow::Rail::Write(Store, &Rails)?;

	crate::Flow::Rail::Write_Touches::Fn(Store, &Touches)?;

	let Rail_Parts:Vec<String> =
		S!(Mapped(Rails, |Each| { format!("{}={}", Each.ID, Each.State) }));

	let Digest = Projective::File::Digest_Of::Fn(&Rail_Parts.join(";"));

	let Touch_Keys:Vec<String> =
		S!(Mapped(Touches, |Each| { format!("{}#{}", Each.Rail, Each.Seq) }));

	Ok(format!(
		"reduce Rail::Reduce -> {} rail(s), {} touch(es), \
		 reduction {:?}",
		Rails.len(),

		Touches.len(),

		crate::Flow::Reduction::Append::Fn(
			Store,

			"Rail::Reduce",

			&Digest,

			&Touch_Keys
		)?
	))
}

use std::path::Path;
