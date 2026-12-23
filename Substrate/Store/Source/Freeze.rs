//! # LibraryStore::Freeze: constants frozen for a build variant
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

	Table: Freeze,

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

		Operational::Seal::One_Of(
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

		Operational::Seal::Sealed("freeze", &Each.ID, &Each.Digest, &Digest_For(Each))?;

		Ok(())
	},

	Message: "every freeze names its id, variant, kind, target, key, value, digest and derivation",
}

/// SHA-256 over the frozen constant's identity and value.
pub fn Digest_For(Each:&Type) -> String {
	Operational::Seal::Digest(&[
		&Each.Variant,
		&Each.Kind,
		&Each.Target,
		&Each.Key,
		&Each.Value,
	])
}

/// One variant's freezes, ordered by `ID`.
pub fn For_Variant(
	Store:&std::path::Path,

	Variant:&str,
) -> Result<Vec<Type>, String> {
	let mut Out:Vec<Type> = Read(Store)?
		.into_iter()
		.filter(|Each| Each.Variant == Variant)
		.collect();

	crate::Family::Sort_By(&mut Out, |Each| Each.ID.clone());

	Ok(Out)
}

/// The seal of a frozen set: SHA-256 over `ID|Digest` lines sorted by `ID`.
pub fn Set_Digest(Rows:&[Type]) -> String {
	crate::Family::Set_Digest(Rows, |Each| &Each.ID, |Each| &Each.Digest)
}

/// Derive `Freeze` rows from the product descriptor and the `Env` facts.
///
/// The single source of truth is `Element/Sky/Public/product.json` beside the
/// store's Land root: every top-level field becomes a `Product` freeze for the
/// variant named by `ProductFlavor` (or `Default`), its value sealed as JSON
/// text. A `Product*` env key overlays the field it names
/// (`ProductDataFolderName` -> `dataFolderName`, ...), so the freeze records
/// what the build reads after Maintain's merge. A store with no product
/// descriptor (a scratch store) derives from the `Product*` env keys alone.
/// The variant's `Platform` flags follow from the host OS (`Platform_Rows`).
pub fn Derive(Store:&std::path::Path) -> Result<Vec<Type>, String> {
	let Envs = crate::Env::Read(Store)?;

	let Variant = Envs
		.iter()
		.find(|Each| Each.Key == "ProductFlavor")
		.map(|Each| Each.Value.clone())
		.filter(|Each| !Each.is_empty())
		.unwrap_or_else(|| "Default".to_string());

	let mut Fields:bbtree::unsync::BBTreeMap<String, (String, String)> =
		bbtree::unsync::BBTreeMap::new();

	// The product descriptor, when the store sits in a Land tree.
	let Descriptor = S!(Tabular::Address::Root(Store)
		.map(|Root| Root.join("Element/Sky/Public/product.json"))
		|> Default);

	if Descriptor.is_file() {
		let Text = std::fs::read_to_string(&Descriptor).map_err(|Cause| {
			format!("product descriptor {}: {Cause}", Descriptor.display())
		})?;

		let Value:serde_json::Value =
			serde_json::from_str(&Text).map_err(|Cause| {
				format!("product descriptor {}: {Cause}", Descriptor.display())
			})?;

		match Value {
			serde_json::Value::Object(Object) => {
				for (Key, Field) in Object {
					let Literal = serde_json::to_string(&Field)
						.unwrap_or_else(|_| String::from("null"));

					Fields.insert(
						Key,
						(
							Literal,
							String::from("Element/Sky/Public/product.json"),
						),
					);
				}
			},

			_ => {
				return Err(format!(
					"product descriptor {} is not an object",
					Descriptor.display()
				));
			},
		}
	}

	// The env overlay: a `Product*` key names the product field it sets.
	for Each in Envs.iter().filter(|Each| Each.Key.starts_with("Product")) {
		let Field = S!(Take_Some_Or(Field_Of(&Each.Key), Each, continue));

		let Literal = serde_json::to_string(&Each.Value)
			.unwrap_or_else(|_| String::from("\"\""));

		Fields
			.insert(Field.to_string(), (Literal, format!("Env/{}", Each.Key)));
	}

	let mut Rows:Vec<Type> = Fields
		.into_iter()
		.map(|(Key, (Value, Derivation))| {
			let mut Row = Type {
				Derivation,

				Digest:String::new(),

				ID:format!("{Variant}/Product/product/{Key}"),

				Key,

				Kind:"Product".to_string(),

				Target:"product".to_string(),

				Value,

				Variant:Variant.clone(),
			};

			Row.Digest = Digest_For(&Row);

			Row
		})
		.collect();

	// The platform constants the host build proves, for the same variant. A
	// target axis does not exist yet, so a native build freezes the host's
	// platform; cross-compiling needs a declared target instead of this host.
	Rows.extend(Platform_Rows(&Variant));

	crate::Family::Sort_By(&mut Rows, |Each| Each.ID.clone());

	Ok(Rows)
}

/// The `platform.ts` exports a native desktop build proves: one `Platform`
/// freeze per flag, `true` for the host OS and `false` for the other arms.
fn Platform_Rows(Variant:&str) -> Vec<Type> {
	let OS = std::env::consts::OS;

	let Mac = OS == "macos";

	let Windows = OS == "windows";

	let Linux = OS == "linux";

	let Flags:[(&str, bool); 11] = [
		("isWindows", Windows),
		("isMacintosh", Mac),
		("isLinux", Linux),
		("isLinuxSnap", false),
		("isChromeOS", false),
		("isNative", true),
		("isElectron", false),
		("isWeb", false),
		("isIOS", false),
		("isMobile", false),
		("isCI", false),
	];

	Flags
		.iter()
		.map(|(Key, Value)| {
			let mut Row = Type {
				Derivation:format!("platform.ts/host/{OS}"),

				Digest:String::new(),

				ID:format!("{Variant}/Platform/vs/base/common/platform/{Key}"),

				Key:Key.to_string(),

				Kind:"Platform".to_string(),

				Target:"vs/base/common/platform".to_string(),

				Value:Value.to_string(),

				Variant:Variant.to_string(),
			};

			Row.Digest = Digest_For(&Row);

			Row
		})
		.collect()
}

/// The product field a `Product*` env key names, or `None` for a key that is
/// not a product field (`ProductFlavor` names the variant).
fn Field_Of(Key:&str) -> Option<&'static str> {
	match Key {
		"ProductVersion" => Some("version"),

		"ProductCommit" => Some("commit"),

		"ProductQuality" => Some("quality"),

		"ProductNameShort" => Some("nameShort"),

		"ProductNameLong" => Some("nameLong"),

		"ProductApplicationName" => Some("applicationName"),

		"ProductDataFolderName" => Some("dataFolderName"),

		"ProductSharedDataFolderName" => Some("sharedDataFolderName"),

		"ProductUrlProtocol" => Some("urlProtocol"),

		"ProductServerApplicationName" => Some("serverApplicationName"),

		"ProductEmbedderIdentifier" => Some("embedderIdentifier"),

		_ => None,
	}
}
