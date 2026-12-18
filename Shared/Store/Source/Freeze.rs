//! # Store::Freeze: constants frozen for a build variant
//!
//! ## What this is
//!
//! `Freeze` rows: `{ Id, Variant, Kind, Target, Key, Value, Digest, Derivation
//! }`
//! - one record per constant a build freezes for a variant (for example
//! `isMacintosh = true` for `macos-arm64-desktop`, `product.dataFolderName =
//! ".fiddee"`, or a `Define` for a module export). `Digest` is SHA-256 over
//! `Variant|Kind|Target|Key|Value` and is checked at write, so a row cannot be
//! edited without re-sealing. `For_Variant(Store, Variant)` returns one
//! variant's freezes ordered by `Id`; `Set_Digest(Rows)` seals the whole set
//! (the value a `Lock` row pins).
//!
//! ## Why it exists
//!
//! The other half of the build - Rest, Maintain - locks VS Code's runtime by
//! folding product fields, folder names and platform detection into constants
//! and pruning the dead branches. Those constants were implicit in code. As
//! rows they are facts: a variant's frozen set has one identity (`Set_Digest`),
//! a `Lock` can pin it, `Generated/Freezes.rs` materialises it for the binary,
//! and a consumer can read exactly what a build froze.
//!
//! ## What it refuses
//!
//! - A freeze without id, variant, kind, target, key or value: refused.
//! - A kind outside `Define` / `Product` / `Folder` / `Platform` / `Exclude` /
//!   `Configure` / `Substitute`: refused.
//! - A digest that does not match the row: refused (the row is self-sealing).

Family! {

	Freeze,

	Schema: "Land.Knowledge.Freeze/dev",

	Table: Freeze,

	Title: "Freezes",

	Projection: "freezes",

	Keys: Summary,

	Scope_By: Variant,

	Fields {
		/// The freeze id (`Variant/Kind/Target/Key`).
		Id: String,

		/// The build variant this constant is frozen for.
		Variant: String,

		/// `Define` | `Product` | `Folder` | `Platform` | `Exclude` |
		/// `Configure` | `Substitute`.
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

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty()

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

		if !matches!(
			Each.Kind.as_str(),

			"Define" | "Product" | "Folder" | "Platform" | "Exclude" | "Configure" | "Substitute" | "Binary" | "Concept"
		) {
			return Err(format!(
				"a freeze kind is Define, Product, Folder, Platform, Exclude, Configure, Substitute, Binary or Concept (got `{}`)",

				Each.Kind
			));
		}

		let Expected = format!(
			"{}/{}/{}/{}",

			Each.Variant, Each.Kind, Each.Target, Each.Key
		);

		if Each.Id != Expected {
			return Err(format!(
				"freeze id `{}` must be `{Expected}`",

				Each.Id
			));
		}

		if serde_json::from_str::<serde_json::Value>(&Each.Value).is_err() {
			return Err(format!(
				"freeze `{}` value `{}` is not a JSON literal",

				Each.Id, Each.Value
			));
		}

		let Computed = Digest_For(Each);

		if Each.Digest != Computed {
			return Err(format!(
				"freeze `{}` digest `{}` != computed `{Computed}`",

				Each.Id, Each.Digest
			));
		}

		Ok(())
	},

	Message: "every freeze names its id, variant, kind, target, key, value, digest and derivation",
}

/// SHA-256 over the frozen constant's identity and value.
pub fn Digest_For(Each:&Type) -> String {
	crate::Model::Digest_Of(&format!(
		"{}|{}|{}|{}|{}",
		Each.Variant, Each.Kind, Each.Target, Each.Key, Each.Value
	))
}

/// One variant's freezes, ordered by `Id`.
pub fn For_Variant(
	Store:&std::path::Path,

	Variant:&str,
) -> Result<Vec<Type>, String> {
	let mut Out:Vec<Type> = Read(Store)?
		.into_iter()
		.filter(|Each| Each.Variant == Variant)
		.collect();

	Out.sort_by(|A, B| A.Id.cmp(&B.Id));

	Ok(Out)
}

/// The seal of a frozen set: SHA-256 over `Id|Digest` lines sorted by `Id`.
pub fn Set_Digest(Rows:&[Type]) -> String {
	let mut Lines:Vec<String> = Rows
		.iter()
		.map(|Each| format!("{}|{}", Each.Id, Each.Digest))
		.collect();

	Lines.sort();

	crate::Model::Digest_Of(&Lines.join("\n"))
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

	let mut Fields:std::collections::BTreeMap<String, (String, String)> =
		std::collections::BTreeMap::new();

	// The product descriptor, when the store sits in a Land tree.
	let Descriptor = crate::Address::Root(Store)
		.map(|Root| Root.join("Element/Sky/Public/product.json"))
		.unwrap_or_default();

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
		let Field = match Field_Of(&Each.Key) {
			Some(Each) => Each,

			None => continue,
		};

		let Literal = serde_json::to_string(&Each.Value)
			.unwrap_or_else(|_| String::from("\"\""));

		Fields
			.insert(Field.to_string(), (Literal, format!("Env/{}", Each.Key)));
	}

	let mut Rows:Vec<Type> = Fields
		.into_iter()
		.map(|(Key, (Value, Derivation))| {
			let mut Row = Type {
				Id:format!("{Variant}/Product/product/{Key}"),

				Variant:Variant.clone(),

				Kind:"Product".to_string(),

				Target:"product".to_string(),

				Key,

				Value,

				Digest:String::new(),

				Derivation,
			};

			Row.Digest = Digest_For(&Row);

			Row
		})
		.collect();

	// The platform constants the host build proves, for the same variant. A
	// target axis does not exist yet, so a native build freezes the host's
	// platform; cross-compiling needs a declared target instead of this host.
	Rows.extend(Platform_Rows(&Variant));

	Rows.sort_by(|A, B| A.Id.cmp(&B.Id));

	Ok(Rows)
}

/// The `platform.ts` exports a native desktop build proves: one `Platform`
/// freeze per flag, `true` for the host OS and `false` for the other arms.
fn Platform_Rows(Variant:&str) -> Vec<Type> {
	let Os = std::env::consts::OS;

	let Mac = Os == "macos";

	let Windows = Os == "windows";

	let Linux = Os == "linux";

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
				Id:format!("{Variant}/Platform/vs/base/common/platform/{Key}"),

				Variant:Variant.to_string(),

				Kind:"Platform".to_string(),

				Target:"vs/base/common/platform".to_string(),

				Key:Key.to_string(),

				Value:Value.to_string(),

				Digest:String::new(),

				Derivation:format!("platform.ts/host/{Os}"),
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
