//! # Identity::Emit: set the build identity directives
//!
//! ## Contract
//!
//! - `Fn(Directives, Package) -> Result<(), String>`: read the package
//!   inventory, capture the identity, merge the inventory's watch/rerun
//!   directives, and set `LAND_BUILD_IDENTITY` and `LAND_BUILD_IDENTITY_JSON`
//!   on `Directives`, warning the fingerprint.
//! - `Standard() -> Result<(), String>`: the whole default build-script body:
//!   new `Build`, `Package_Boilerplate`, `Fn(Directives, current_dir)`, and
//!   `Emit`.
//! - `MUST` derive the identity through `Inventory`, `Capture`, `Fingerprint`
//!   and `Render`; the caller supplies only the package directory.
//! - Refuses an unreadable inventory, a capture failure, or an unparseable
//!   directive list (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not emit the directives; the caller calls `Directives.Emit()`.
//! - Does not check `Cargo.toml`'s package version; the caller owns that.

use std::path::Path;

use Compositional::Build::Build;

/// Capture `Package`'s identity and set the identity directives on
/// `Directives`.
pub fn Fn(Directives:&mut Build, Package:&Path) -> Result<(), String> {
	let Inventory = super::Inventory::Fn(Package).map_err(|Each| {
		format!("the build inventory cannot be read: {Each:?}")
	})?;

	let (Identity, _Evidence) =
		super::Capture::Fn(&Inventory, |Name| std::env::var(Name).ok())
			.map_err(|Each| {
				format!("the build identity cannot be captured: {Each:?}")
			})?;

	let DirectiveText = super::Inventory::Directive::Fn(&Inventory).join("\n");

	let InventoryDirectives = Build::Parse(&DirectiveText)?;

	Directives.Merge(&InventoryDirectives);

	let Build = super::Fingerprint::Fn(&Identity);

	let Version = super::Render::Fn(
		super::Render::Projection::Enum::Version,
		&Identity,
		&Build,
	);

	let JSON = super::Render::Fn(
		super::Render::Projection::Enum::JSON,
		&Identity,
		&Build,
	);

	Directives.Set("LAND_BUILD_IDENTITY", &Version);

	Directives.Set("LAND_BUILD_IDENTITY_JSON", &JSON);

	Directives.Warn(&format!("build identity {Build}"));

	Ok(())
}

/// The default build-script body: emit the package version and the identity
/// directives for the current package.
///
/// # Errors
///
/// Returns `Err` when the manifest cannot be read or the identity cannot be
/// captured.
pub fn Standard() -> Result<(), String> {
	let mut Directives = Build::New();

	Compositional::Environment::Package_Boilerplate(&mut Directives)?;

	let Package = std::env::current_dir().map_err(|Each| Each.to_string())?;

	Fn(&mut Directives, &Package)?;

	Directives.Emit()?;

	Ok(())
}
