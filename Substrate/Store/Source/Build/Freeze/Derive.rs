//! # LibraryStore::Build::Freeze::Derive: derive `Freeze` rows from the product descriptor and the `Env` facts

/// Derive `Freeze` rows from the product descriptor and the `Env` facts.
///
/// The single source of truth is `Element/Sky/Public/product.json` beside the
/// store's Land root: every top-level field becomes a `Product` freeze for the
/// variant named by `ProductFlavor` (or `Default`), its value sealed as JSON
/// text. A `Product*` env key overlays the field it names
/// (`ProductDataFolderName` -> `dataFolderName`, ...), so the freeze records
/// what the build reads after Maintain's merge. A store with no product
/// descriptor (a scratch store) derives from the `Product*` env keys alone.
/// The variant's `Platform` flags are derived from the pinned VS Code
/// `platform.ts` for the resolved build target (OS, host mode, CI and mobile
/// axes from the build environment) through `Platform_Rows`/`Platform`.
pub fn Fn(Store: &std::path::Path) -> Result<Vec<Type>, String> {
	let Envs = crate::Runtime::Env::Read(Store)?;

	let Root = Tabular::Storage::Address::Root::Fn(Store).ok();

	let Variant = Envs
		.iter()
		.find(|Each| Each.Key == "ProductFlavor")
		.map(|Each| Each.Value.clone())
		.filter(|Each| !Each.is_empty())
		.unwrap_or_else(|| "Default".to_string());

	let mut Fields: bbtree::unsync::BBTreeMap<String, (String, String)> =
		bbtree::unsync::BBTreeMap::new();

	// The product descriptor, when the store sits in a Land tree.
	let Descriptor = S!(Tabular::Storage::Address::Root::Fn(Store)
		.map(|Root| Root.join("Element/Sky/Public/product.json"))
		|> Default);

	if Descriptor.is_file() {
		let File = std::fs::File::open(&Descriptor).map_err(|Cause| {
			format!("product descriptor {}: {Cause}", Descriptor.display())
		})?;

		let Eliminated: serde_json::Value = serde_json::from_reader(
			std::io::BufReader::new(File),
		)
		.map_err(|Cause| {
			format!("product descriptor {}: {Cause}", Descriptor.display())
		})?;

		match Eliminated {
			serde_json::Value::Object(Object) => {
				for (Key, Field) in Object {
					Fields.insert(
						Key,
						(
							serde_json::to_string(&Field)
								.unwrap_or_else(|_| String::from("null")),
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
		Fields.insert(
			S!(Take_Some_Or(Field_Of::Fn(&Each.Key), Each, continue))
				.to_string(),
			(
				serde_json::to_string(&Each.Value)
					.unwrap_or_else(|_| String::from("\"\"")),
				format!("Env/{}", Each.Key),
			),
		);
	}

	let mut Rows: Vec<Type> = Fields
		.into_iter()
		.map(|(Key, (Value, Derivation))| {
			let mut Row = Type {
				Derivation,

				Digest: String::new(),

				ID: format!("{Variant}/Product/product/{Key}"),

				Key,

				Kind: "Product".to_string(),

				Target: "product".to_string(),

				Value,

				Variant: Variant.clone(),
			};

			Row.Digest = Digest_For::Fn(&Row);

			Row
		})
		.collect();

	// The platform constants the build target proves, for the same variant:
	// the flag list and expressions come from the pinned `platform.ts`, the
	// target axes from the build environment (`Platform::Target`).
	Rows.extend(Platform_Rows::Fn(Root.as_deref(), &Variant, &Envs)?);

	crate::Foundation::Family::Sort_By::Fn(&mut Rows, |Each| Each.ID.clone());

	Ok(Rows)
}

use super::*;
