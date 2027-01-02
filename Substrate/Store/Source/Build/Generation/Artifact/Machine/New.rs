//! # LibraryStore::Build::Generation::Artifact::Machine::New: create a machine in `Discovered`

impl<K: Kind_Trait> ArtifactMachine<K> {
	/// Create a machine in `Discovered`.
	pub fn New(Kind: K, Current: &str) -> Self {
		Self {
			State: String::from("Discovered"),

			Kind,

			Plan: None,

			Model: None,

			Current: Current.to_string(),

			Rendered: String::new(),

			Changed: false,

			Rows: crate::Lifecycle::Machine::Defaults(),
		}
	}
}

use super::{super::Kind::ArtifactKindTrait as Kind_Trait, *};
use crate::Build::Generation::Effect;
