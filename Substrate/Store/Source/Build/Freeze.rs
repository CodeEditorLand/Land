//! # LibraryStore::Build::Freeze: constants frozen for a build variant
//!
//! ## Contract
//!
//! - `Freeze` rows `{ ID, Variant, Kind, Target, Key, Value, Digest, Derivation
//!   }` MUST record one frozen constant; `Digest` is SHA-256 over
//!   `Variant|Kind|Target|Key|Value` checked at write; `For_Variant` MUST
//!   return rows ordered by `ID`; `Set_Digest` MUST seal the whole set.
//! - A freeze without id, variant, kind, target, key or value, a kind outside
//!   `Define`/`Product`/`Folder`/`Platform`/`Exclude`/`Configure`/`Substitute`/
//!   `Binary`/`Concept`/`Disable`/`Sequential`, or a mismatched digest MUST be
//!   refused.
//!
//! ## Limits
//!
//! - A `Lock` pins `Set_Digest`; `Generated/Freezes.rs` materialises the set
//!   for the binary.
//! - Rows are self-sealing; no unsealed edit.

Family! {

	Freeze,

	Schema: "Land.Knowledge.Freeze/dev",

	Table: Tabular::Storage::Table::Foundation::Store::Freeze::Const,

	Title: "Freezes",

	Projection: "freezes",

	Key_Mode: Summary,

	Scope_By: Variant,

	Field {
		/// The freeze id (`Variant/Kind/Target/Key`).
		ID: String,

		/// The build variant this constant is frozen for.
		Variant: String,

		/// `Define` | `Product` | `Folder` | `Platform` | `Exclude` |
		/// `Configure` | `Substitute` | `Binary` | `Concept` | `Disable` |
		/// `Sequential`.
		Kind: String,

		/// The module specifier or field path the constant lives at.
		Target: String,

		/// The export or field name.
		Key: String,

		/// The frozen literal (JSON text: `"macOS"`, `true`, `".fiddee"`).
		Value: String,

		/// SHA-256 over `Variant|Kind|Target|Key|Value`.
		Digest: String,

		/// Where the constant came from (`product.json`, `platform.ts`, `Policy`).
		Derivation: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty()

			|| Each.Variant.is_empty()

			|| Each.Kind.is_empty()

			|| Each.Target.is_empty()

			|| Each.Key.is_empty()

			|| Each.Value.is_empty()

		{
			return Err(String::from(
				"a freeze needs an id, variant, kind, target, key and value",
			));
		}

		Operational::Seal::One_Of::Fn(
			"freeze",

			&Each.ID,

			"kind",

			&Each.Kind,

			&[
				"Define",

				"Product",

				"Folder",

				"Platform",

				"Exclude",

				"Configure",

				"Substitute",

				"Binary",

				"Concept",

				"Disable",

				"Sequential",
			],
		)?;

		let Expected = format!(
			"{}/{}/{}/{}",

			Each.Variant, Each.Kind, Each.Target, Each.Key
		);

		if Each.ID != Expected {
			return Err(format!(
				"freeze id `{}` must be `{Expected}`",

				Each.ID
			));
		}

		if serde_json::from_str::<serde_json::Value>(&Each.Value).is_err() {
			return Err(format!(
				"freeze `{}` value `{}` is not a JSON literal",

				Each.ID, Each.Value
			));
		}

		Operational::Seal::Sealed::Fn("freeze", &Each.ID, &Each.Digest, &Digest_For::Fn(Each))?;

		Ok(())
	},

	Message: "every freeze names its id, variant, kind, target, key, value, digest and derivation",
}

pub mod Digest_For;

pub mod For_Variant;

pub mod Set_Digest;

pub mod Derive;

pub mod Platform;

pub mod Platform_Rows;

pub mod Field_Of;
