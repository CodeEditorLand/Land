//! # Syntactic::TypeScript::Model::Value::Check: Check

impl super::ModelValueEnum {

	/// Refuse a malformed value: a duplicate object key.
	///
	/// # Errors
	///
	/// Returns the path and reason of the first schema collision.
	pub fn Check(&self, Path:&str) -> Result<(), String> {
		match self {
			Value::Object(Members)

			| Value::Object_Compact(Members)

			| Value::Object_Spaced(Members)

			| Value::InlineObject(Members)

			| Value::InlineObject_Optional(Members) => {
				let mut Keys:BBTreeSet<&str> = BBTreeSet::new();

				for (Key, Item) in Members {
					if !Keys.insert(Key.as_str()) {
						return Err(format!(
							"{Path}: duplicate object key `{Key}`"
						));
					}

					Item.Check(&format!("{Path}.{Key}"))?;
				}
			},

			Value::Array(Items)

			| Value::Array_Inline(Items)

			| Value::InlineArray(Items) => {
				for (Index, Item) in Items.iter().enumerate() {
					Item.Check(&format!("{Path}[{Index}]"))?;
				}
			},

			Value::AsConst(Inner) => {
				Inner.Check(Path)?;
			},

			Value::Satisfies(Inner, _) => {
				Inner.Check(Path)?;
			},

			Value::Call { Args, .. } => {
				for (Index, Arg) in Args.iter().enumerate() {
					Arg.Check(&format!("{Path}({Index})"))?;
				}
			},

			Value::Union(Items) => {
				for (Index, Item) in Items.iter().enumerate() {
					Item.Check(&format!("{Path}[{Index}]"))?;
				}
			},

			_ => {},
		}

		Ok(())
	}
}

use bbtree::unsync::BBTreeSet;

use crate::TypeScript::Model::Value::ModelValueEnum as Value;
