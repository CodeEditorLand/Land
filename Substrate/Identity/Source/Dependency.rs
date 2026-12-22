//! # Identity::Dependency: the resolution the build was made with
//!
//! ## Contract
//!
//! - `Fn(Schema, Profile, &Inventory::Struct) ->
//!   Error::Result::Type<Coverage::Enum>`: read the lockfile text named by
//!   `Inventory.Lock`, seal it under the `Dependency` question, and return
//!   `Complete` coverage.
//! - `MUST` digest the lockfile's own text rather than a parsed manifest
//!   (mechanism: `Seal::Fn(Profile, &Name, Text.as_str())`).
//! - `MUST` derive the namespace from `Domain::Name::Fn` with the `Dependency`
//!   question (mechanism: fixed call).
//! - Refuses a missing `Inventory.Lock`, naming the first probed absent path or
//!   `the package` (mechanism: `Error::Enum::Refused`).
//! - Refuses an unreadable lockfile (mechanism: `Result` with
//!   `Error::Enum::IO`).
//!
//! ## Limits
//!
//! - Does not search for the lockfile; `Inventory::Fn` resolved it.
//! - Does not parse the lockfile or report per-crate versions.
//! - Does not put a path into the digest; only the lockfile bytes enter.
//!
//! Because: a build's bytes depend on which versions resolved, and the
//! lockfile is the one file that states the resolution.
//!
//! Implementation detail: `Name` is used by `Fn` alone.

use super::{Coverage, Digest, Domain, Inventory, Profile, Schema, Seal};

/// The dependency resolution of the workspace the package belongs to.
///
/// # Errors
///
/// Returns `Err` when the inventory declares no lockfile or the lockfile
/// cannot be read.
pub fn Fn(
	Schema:Schema::Type,

	Profile:Profile::Enum,

	Inventory:&Inventory::Struct,
) -> super::Error::Result::Type<Coverage::Enum> {

	let At = match &Inventory.Lock {
		Some(Each) => std::path::PathBuf::from(Each),

		None => {
			// The nearest declared absence is the first path that was probed,
			// so the refusal can say where the resolution was looked for.
			let Probe = Inventory
				.Absent
				.first()
				.cloned()
				.unwrap_or_else(|| "the package".to_string());

			return Err(super::Error::Enum::Refused(format!(
				"no Cargo.lock at {Probe} or above it, so no resolution can \
				 be named"
			)));
		},
	};

	let Text = std::fs::read_to_string(&At).map_err(|Each| {
		super::Error::Enum::IO(format!("{}: {Each}", At.display()))
	})?;

	let Name =
		Domain::Name::Fn(Domain::Question::Enum::Dependency, &Schema, Profile);

	Ok(Coverage::Enum::Complete(Seal::Fn(Profile, &Name, Text.as_str())))
}
