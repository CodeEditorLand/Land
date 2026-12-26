//! # Rail::Flag_From_Path: derive the cfg flag from a capability path
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<String, String>` MUST derive the cfg flag from a
//!   `Capability/<Name>` path.
//! - A raw `land_cap_*` flag, a path without `Capability/`, or an empty name
//!   MUST be refused.
//!
//! ## Limits
//!
//! - Static syntax sugar only; does not emit flags.

/// Derive the cfg flag from a `Capability/<Name>` path.
pub(crate) fn Fn(Path:&str) -> Result<String, String> {

	if Path.starts_with("land_cap_") {
		return Err(String::from(
			"raw `land_cap_*` flag refused; name a `Capability/<Name>` path \
			 instead",
		));
	}

	let Name = Path
		.strip_prefix("Capability/")
		.ok_or_else(|| String::from("expected a `Capability/<Name>` path"))?;

	if Name.is_empty() {
		return Err(String::from("capability path has no name"));
	}

	Ok(Compositional::Cfg::Capability::Capability_Flag::Fn(Name))
}
