//! # Composite::Level: the five Composite levels, outer to inner
//!
//! ## Contract
//!
//! - `Level` enumerates Products -> Application -> Orchestration -> Assemblies
//!   -> Composite; `Depth` is the distance from the pure layer; `All` returns
//!   every level outer to inner; `Parse` reads one by name.
//!
//! ## Limits
//!
//! - Pure value type; no ordering beyond the enum's derived `Ord`.

/// One level in Products -> Application -> Orchestration -> Assemblies ->
/// Composite.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Level {

	/// The shipped application or product.
	Products,

	/// An application workspace and its elements.
	Application,

	/// The orchestration composition layer.
	Orchestration,

	/// A named group of Composite materials.
	Assemblies,

	/// The pure material layer.
	Composite,
}

impl Level {

	/// Distance from the pure layer (Composite = 0).
	pub fn Depth(self) -> u8 {
		match self {
			Level::Composite => 0,

			Level::Assemblies => 1,

			Level::Orchestration => 2,

			Level::Application => 3,

			Level::Products => 4,
		}
	}

	/// The level's name.
	pub fn Name(self) -> &'static str {
		match self {
			Level::Products => "Products",

			Level::Application => "Application",

			Level::Orchestration => "Orchestration",

			Level::Assemblies => "Assemblies",

			Level::Composite => "Composite",
		}
	}

	/// Every level, outer to inner.
	pub fn All() -> [Self; 5] {
		[
			Level::Products,

			Level::Application,

			Level::Orchestration,

			Level::Assemblies,

			Level::Composite,
		]
	}

	/// Parse a level from its name.
	pub fn Parse(Name:&str) -> Option<Self> {
		Self::All().into_iter().find(|Each| Each.Name() == Name)
	}
}
