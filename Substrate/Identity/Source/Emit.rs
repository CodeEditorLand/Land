//! # Identity::Emit: set the build identity directives
//!
//! ## Contract
//!
//! - `Fn(Directives, Package) -> Result<(), String>`: read the package
//!   inventory, capture the identity, merge the inventory's watch/rerun
//!   directives, and set `LAND_BUILD_IDENTITY` and `LAND_BUILD_IDENTITY_JSON`
//!   on `Directives`, warning the fingerprint.
//! - `Standard::Fn() -> Result<(), String>`: the whole default build-script
//!   body: new `Build`, `Environment::Manifest::Package_Boilerplate::Fn`,
//!   `Emit::Fn(Directives, current_dir)`, and `Emit`.
//! - `MUST` derive the identity through `Inventory`, `Capture`, `Fingerprint`
//!   and `Render`; the caller supplies only the package directory.
//! - Refuses an unreadable inventory, a capture failure, or an unparseable
//!   directive list (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not emit the directives; the caller calls `Directives.Emit()`.
//! - Does not check `Cargo.toml`'s package version; the caller owns that.

pub mod Standard;

/// Capture `Package`'s identity and set the identity directives on
/// `Directives`.
pub fn Fn(Directives: &mut Build, Package: &Path) -> Result<(), String> {

	let Inventory = super::Inventory::Read::Fn(Package).map_err(|Each| {
		format!("the build inventory cannot be read: {Each:?}")
	})?;

	let (Identity, _Evidence) = super::Capture::Fn(&Inventory, |Name| {
		Hosted::Environment::Read::String(Name)
	})
	.map_err(|Each| {
		format!("the build identity cannot be captured: {Each:?}")
	})?;

	Directives.Merge(&Build::Parse(
		&super::Inventory::Directive::Fn(&Inventory).join("\n"),
	)?);

	let Build = super::Fingerprint::Fn(&Identity);

	let Version = super::Render::Fn(
		super::Render::Projection::RenderProjection::Version,

		&Identity,

		&Build,
	);

	let JSON = super::Render::Fn(
		super::Render::Projection::RenderProjection::JSON,

		&Identity,

		&Build,
	);

	Directives.Set("LAND_BUILD_IDENTITY", &Version);

	Directives.Set("LAND_BUILD_IDENTITY_JSON", &JSON);

	Directives.Warn(&format!("build identity {Build}"));

	Ok(())
}

use std::path::Path;

use Compositional::Build::Build::BuildBuild as Build;
