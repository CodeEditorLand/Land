//! # Hosted::ExtensionManifest::ContributionSectionRoute: how Land delivers one contributes section
//!
//! ## Contract
//!
//! - `Enum::Typed`: typed rows exist for the section (and the raw contributes
//!   still reaches the stock extension point unchanged).
//! - `Enum::Stock`: no typed row family is compiled; the stock extension point
//!   processes the raw `contributes` entry directly.

/// How Land delivers one `contributes` section: either the section has a typed
/// row family compiled into a runtime owner, or only the raw `contributes`
/// pass-through reaches the stock extension point that owns it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {
	/// Typed rows exist for the section (and the raw contributes still reaches
	/// the stock extension point unchanged).
	Typed,

	/// No typed row family is compiled; the stock extension point processes the
	/// raw `contributes` entry directly.
	Stock,
}
