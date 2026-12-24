//! # LibraryStore::Build::Generation::Artifact::Machine::New

use super::*;

use super::super::Kind::Trait as Kind_Trait;
use crate::Build::Generation::Effect;

impl<K:Kind_Trait> Struct<K> {
	/// Create a machine in `Discovered`.
	pub fn New(Kind:K, Current:&str) -> Self {
		Self {
			State:String::from("Discovered"),

			Kind,

			Plan:None,

			Model:None,

			Current:Current.to_string(),

			Rendered:String::new(),

			Changed:false,

			Rows:crate::Lifecycle::Machine::Defaults(),
		}
	}
}
