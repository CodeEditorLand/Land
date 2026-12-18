//! # Template: StoreNotice's local lexeme
//!
//! ## What this is
//!
//! StoreNotice has no crate-specific shapes; its local `N!` inherits the shared
//! Factory lexicon through `L! { local N }`.
//!
//! ## Why it exists
//!
//! The crate's call sites read `N!(...)` for the shared shapes; one local
//! declaration keeps that name stable while the shared lexicon owns every
//! atom and shape.
//!
//! ## What it refuses
//!
//! - Crate-specific shapes: none are declared here; unknown lexemes fall back
//!   to the shared Factory lexicon.

use FactoryMacro::L;

L! {
	local N
}
