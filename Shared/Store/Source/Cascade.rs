//! # Store::Cascade: the reducer fixed point
//!
//! ## What this is
//!
//! One driver that runs the registered reducers in order - `Rail::Reduce`, then
//! `Manifest::Derive_From_Rails`, then `Feature::Derive`, then `Check::Run` -
//! until a whole pass appends no new `Reduction` row. Each appended row is
//! named in the returned step list; an already-consistent store returns an
//! empty list (fixed point).
//!
//! ## Why it exists
//!
//! Running one reducer by hand leaves the next one stale until someone
//! remembers to run it. The cascade is the subscription the journal implies: a
//! reduction is the event, the next reducer is the subscriber, the fixed point
//! is the quiet state.
//!
//! ## What it refuses
//!
//! - A runaway: at most four passes; the fifth returns an error naming the
//!   loop.
//! - A silent failure: any reducer error is returned with its step name.

use std::path::Path;

use crate::{Check, Manifest, Model, Rail, Reduction, Selection};

/// The reducers the cascade drives, in order.
pub const Reducers:&[&str] = &[
	"Rail::Reduce",
	"Manifest::Derive_From_Rails",
	"Feature::Derive",
	"Check::Run",
];

/// Run the cascade until a pass appends nothing; returns the steps that
/// changed.
pub fn Run(Store:&Path) -> Result<Vec<String>, String> {
	let mut Steps:Vec<String> = Vec::new();

	for Pass in 1..=4 {
		let mut Changed = false;

		// 1. Rails for the active selection.
		let Active = Selection::Active(Store)?;

		let Capabilities = crate::Capability::Read(Store)?;

		let Compositions = crate::Composition::Read(Store)?;

		let Routes = crate::Route::Read(Store)?;

		let Existing = Rail::Read(Store).unwrap_or_default();

		let (Rails, Touches) = Rail::Reduce(
			&Capabilities,
			&Compositions,
			&Routes,
			&Active.Composition,
			&Existing,
		)?;

		Rail::Write(Store, &Rails)?;

		Rail::Write_Touches(Store, &Touches)?;

		let Digest = Model::Digest_Of(
			&Rails
				.iter()
				.map(|Each| format!("{}={}", Each.Id, Each.State))
				.collect::<Vec<_>>()
				.join(";"),
		);

		let Touch_Keys:Vec<String> = Touches
			.iter()
			.map(|Each| format!("{}#{}", Each.Rail, Each.Seq))
			.collect();

		if let Some(Seq) =
			Reduction::Append(Store, "Rail::Reduce", &Digest, &Touch_Keys)?
		{
			Steps.push(format!("Rail::Reduce #{}", Seq));

			Changed = true;
		}

		// 2. Manifests from rails, one per composition.
		let Manifests:Vec<Manifest::Type> = Compositions
			.iter()
			.map(|One| -> Result<Manifest::Type, String> {
				let (Reduced, _) = Rail::Reduce(
					&Capabilities,
					&Compositions,
					&Routes,
					&One.Id,
					&[],
				)?;

				Ok(Manifest::Derive_From_Rails(
					One,
					&Reduced,
					&Capabilities,
					&Routes,
				))
			})
			.collect::<Result<_, _>>()?;

		Manifest::Write(Store, &Manifests)?;

		let Digest = Model::Digest_Of(
			&Manifests
				.iter()
				.map(|Each| {
					format!(
						"{}|{}|{}",
						Each.Composition,
						Each.Included.join(","),
						Each.Forbidden.join(",")
					)
				})
				.collect::<Vec<_>>()
				.join(";"),
		);

		if let Some(Seq) = Reduction::Append(
			Store,
			"Manifest::Derive_From_Rails",
			&Digest,
			&[],
		)? {
			Steps.push(format!("Manifest::Derive_From_Rails #{}", Seq));

			Changed = true;
		}

		// 3. Features from the VSCode declarations (Schema), capabilities and
		//    routes.
		let Features = crate::Feature::Derive(Store)?;

		crate::Feature::Write(Store, &Features)?;

		let Digest = Model::Digest_Of(
			&Features
				.iter()
				.map(|Each| {
					format!("{}|{}|{}", Each.Id, Each.Element, Each.Type)
				})
				.collect::<Vec<_>>()
				.join(";"),
		);

		if let Some(Seq) =
			Reduction::Append(Store, "Feature::Derive", &Digest, &[])?
		{
			Steps.push(format!("Feature::Derive #{}", Seq));

			Changed = true;
		}

		// 4. Diagnostics over the new rails and manifests.
		let Diagnostics = Check::Run(Store)?;

		let Digest = Model::Digest_Of(
			&Diagnostics
				.iter()
				.map(|Each| format!("{}@{}", Each.Check, Each.Subject))
				.collect::<Vec<_>>()
				.join(";"),
		);

		if let Some(Seq) = Reduction::Append(Store, "Check::Run", &Digest, &[])?
		{
			Steps.push(format!("Check::Run #{}", Seq));

			Changed = true;
		}

		if !Changed {
			return Ok(Steps);
		}

		if Pass == 4 {
			return Err(format!(
				"cascade did not reach a fixed point in 4 passes: {Steps:?}"
			));
		}
	}

	Ok(Steps)
}
