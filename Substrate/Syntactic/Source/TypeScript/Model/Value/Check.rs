//! # Syntactic::TypeScript::Model::Value::Check: Check

use std::collections::BTreeSet;

use crate::TypeScript::Model::Value::Enum as Value;

impl super::Enum {
	/// Refuse a malformed value: a duplicate object key or an array whose
	/// object elements disagree on their key set.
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
				let mut Keys:BTreeSet<&str> = BTreeSet::new();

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
				let mut Schema:Option<Vec<&str>> = None;

				for (Index, Item) in Items.iter().enumerate() {
					Item.Check(&format!("{Path}[{Index}]"))?;

					if let Value::Object(Members)
					| Value::Object_Compact(Members)
					| Value::Object_Spaced(Members)
					| Value::InlineObject(Members) = Item
					{
						let Keys:Vec<&str> = Members
							.iter()
							.map(|(Key, _)| Key.as_str())
							.collect();

						match &Schema {
							Some(First) => {
								if *First != Keys {
									return Err(format!(
										"{Path}: array element {Index} \
										 changes the object schema"
									));
								}
							},

							None => Schema = Some(Keys),
						}
					}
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
