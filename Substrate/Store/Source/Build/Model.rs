//! # LibraryStore::Build::Model: the projection template every owner uses
//!
//! ## Contract
//!
//! - `Projection!` MUST emit a `Plan` with `Column` templates and render from
//!   the Store rows.
//! - `Check` MUST refuse a missing or stale projection and name both digests.
//! - `Requirement` MUST project the generated `Projection_Current` requirement.
//!
//! ## Limits
//!
//! - Shared projection template only; the generic renderer and file gate live
//!   in `Projective`.
//! - An empty file name or non-deterministic render is refused.

use std::path::Path;

use crate::Workflow::Receipt;
use crate::Projection::Requirement as Projection_Requirement;

/// Declare one Model projection from one declaration: the plan (columns and
/// `{Field}` templates) and the render function that reads the rows.
///
/// The plan const lives inside the generated function, so a projection is one
/// invocation instead of a plan const, a render function and a registry entry
/// at three sites. `$Rows` is the store reader (`LibraryStore::X::Read`);
/// `$Title` is the projection title the requirements and the Model file use.
#[macro_export]
macro_rules! Projection {

	(
		$Name:ident,

		$Title:literal,

		$Rows:path,

		[$(($Header:literal, $Template:literal)),+ $(,)?]
		$(, Selection: $Selection:expr)? $(,)?
	) => {
		/// Render this projection from the store rows.
		pub fn $Name(
			Store:&std::path::Path,

			Revision:&str,
		) -> Result<String, String> {
			const PLAN:Projective::Render::Plan::Struct = Projective::Render::Plan::Struct {
				Element:env!("CARGO_PKG_NAME"),

				Title:$Title,

				Destination:"",

				Selection:"",

				Columns:&[
					$(Projective::Render::Column::Struct {
						Header:$Header,
						Template:$Template,
					}),+
				],
			};

			let Rows = $Rows(Store)?;

			let Values:Vec<serde_json::Value> = Rows
				.iter()
				.map(|One| {
					serde_json::to_value(One)
						.map_err(|Each| format!("{Each}"))
				})
				.collect::<Result<Vec<_>, String>>()?
				.into_iter()

				$( .filter($Selection) )?
				.collect();

			Ok(Projective::Render::Table::Fn(&PLAN, Revision, &Values))
		}
	};
}

pub mod Schemas;

pub mod Conditions;

pub mod Check;

pub mod Requirement;

pub mod Capabilities;

pub mod Compositions;

pub mod Terminals;

pub mod Manifests;

pub mod Reducers;

pub mod Features;

pub mod Reductions;

pub mod Key;

pub mod Checks;

pub mod Diagnostics;

pub mod Rails;

pub mod Touches;

pub mod Subscriptions;

pub mod Selections;

pub mod Services;

pub mod Channels;

pub mod Proxies;

pub mod Routes;

pub mod Machines;

pub mod States;

pub mod Changes;

pub mod Receipts;

pub mod Replay;

