//! # Identity::Emit::Standard: the default build-script body
//!
//! ## Contract
//!
//! - `Fn() -> Result<(), String>`: the whole default build-script body: new
//!   `Build`, `Environment::Manifest::Package_Boilerplate::Fn`,
//!   `Emit::Fn(Directives, current_dir)`, and `Emit`.
//!
//! ## Limits
//!
//! - Does not check `Cargo.toml`'s package version; `Package_Boilerplate::Fn`
//!   emits it.

/// The default build-script body: emit the package version and the identity
/// directives for the current package.
///
/// # Errors
///
/// Returns `Err` when the manifest cannot be read or the identity cannot be
/// captured.
pub fn Fn() -> Result<(), String> {

	let mut Directives = Build::New();

	Compositional::Environment::Manifest::Package_Boilerplate::Fn(
		&mut Directives,
	)?;

	super::Fn(
		&mut Directives,

		&std::env::current_dir().map_err(|Each| Each.to_string())?,
	)?;

	Directives.Emit()?;

	Ok(())
}

use Compositional::Build::Build::BuildBuild as Build;
