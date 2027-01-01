//! # Composite::Structure::Level::Level: Level

/// One level in Products -> Application -> Orchestration -> Assemblies ->
/// Composite.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LevelLevelEnum {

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

pub mod All;

pub mod Depth;

pub mod Name;

pub mod Parse;
