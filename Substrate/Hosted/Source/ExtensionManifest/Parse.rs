//! # Hosted::ExtensionManifest::Parse: parse one extension manifest value into the typed, normalized form

/// Parse one extension's manifest value into the typed, normalized form.
pub fn Fn(Directory: &str, Source: &Value) -> Manifest {
	let Publisher = Text(Source, "publisher").unwrap_or_else(|| {
		Directory.split('.').next().unwrap_or("unknown").to_string()
	});

	let Name = Text(Source, "name").unwrap_or_else(|| {
		let Suffix = match Directory.contains('.') {
			true => Directory.split('.').skip(1).collect::<Vec<_>>().join("."),

			false => String::new(),
		};

		match Suffix.is_empty() {
			true => Directory.to_string(),

			false => Suffix,
		}
	});

	let Version =
		Text(Source, "version").unwrap_or_else(|| "0.0.0".to_string());

	let ID = format!("{Publisher}.{Name}");

	let Contributes =
		Source.get("contributes").cloned().unwrap_or_else(|| json!({}));

	let Declared = Strings(Source, "activationEvents");

	let Implicit = Implicit_Activation_Events(Source);

	let Normalized = Normalized_Activation_Events(&ID, Source, &Implicit);

	let mut Commands: Vec<String> = Vec::new();

	let mut Menus: Vec<MenuRow> = Vec::new();

	let mut Keybindings: Vec<KeybindingRow> = Vec::new();

	let mut ConfigurationDefaults: Vec<ConfigurationDefaultRow> = Vec::new();

	let mut Configurations: Vec<ConfigurationRow> = Vec::new();

	let mut Views: Vec<ViewRow> = Vec::new();

	let mut ViewContainers: Vec<ViewContainerRow> = Vec::new();

	let mut Languages: Vec<LanguageRow> = Vec::new();

	let mut Grammars: Vec<GrammarRow> = Vec::new();

	let mut Themes: Vec<ThemeRow> = Vec::new();

	let mut Sections: Vec<SectionRow> = Vec::new();

	let mut SectionEntries: Vec<SectionEntryRow> = Vec::new();

	if let Some(Map) = Contributes.as_object() {
		let mut Names: Vec<&String> = Map.keys().collect();

		Names.sort();

		for Section in Names {
			let Value = &Map[Section];

			Sections.push(SectionRow {
				Count: Section_Count(Value),

				Name: Section.clone(),
			});

			Section_Entries(Section, Value, &mut SectionEntries);
		}

		for Entry in Array(&Contributes, "commands") {
			if let Some(Command) = Text(Entry, "command") {
				Commands.push(Command);
			}
		}

		if let Some(Value::Object(Groups)) =
			Source.pointer("/contributes/menus")
		{
			for (Menu, Items) in Groups {
				for Entry in Items.as_array().map(Vec::as_slice).unwrap_or(&[])
				{
					let Some(Command) = Text(Entry, "command") else {
						continue;
					};

					Menus.push(MenuRow {
						Command,
						Group: Text(Entry, "group").unwrap_or_default(),
						Menu: Menu.clone(),
						When: Text(Entry, "when").unwrap_or_default(),
					});
				}
			}
		}

		for Entry in Array(&Contributes, "keybindings") {
			let Some(Command) = Text(Entry, "command") else {
				continue;
			};

			let When = Text(Entry, "when").unwrap_or_default();

			for (Platform, Field) in [
				("", "key"),
				("mac", "mac"),
				("linux", "linux"),
				("win", "win"),
			] {
				if let Some(Key) = Text(Entry, Field) {
					Keybindings.push(KeybindingRow {
						Command: Command.clone(),
						Key,
						Platform: Platform.to_string(),
						When: When.clone(),
					});
				}
			}
		}

		let mut Nodes: Vec<&Value> = Vec::new();

		match Source.pointer("/contributes/configuration") {
			Some(Value::Array(Items)) => Nodes.extend(Items.iter()),

			Some(Node @ Value::Object(_)) => Nodes.push(Node),

			_ => {},
		}

		for Node in Nodes {
			if let Some(Properties) =
				Node.get("properties").and_then(Value::as_object)
			{
				for (Key, Property) in Properties {
					let Type = Property
						.get("type")
						.and_then(|Each| {
							Each.as_str().map(str::to_string).or_else(|| {
								Each.as_array()
									.and_then(|Items| Items.first())
									.and_then(Value::as_str)
									.map(str::to_string)
							})
						})
						.unwrap_or_default();

					let mut Row = ConfigurationRow {
						Key: Key.clone(),

						Type,
						..ConfigurationRow::default()
					};

					if let Some(Default) = Property.get("default") {
						Row.Default = Some(Default.clone());
					}

					Row.Description = Text(Property, "description");

					Row.MarkdownDescription =
						Text(Property, "markdownDescription");

					Row.Scope = Text(Property, "scope");

					for (Name, Field) in
						[("enum", &mut Row.Enum), ("tags", &mut Row.Tags)]
					{
						if let Some(Items) =
							Property.get(Name).and_then(Value::as_array)
						{
							*Field = Some(Value::Array(Items.clone()));
						}
					}

					if let Some(Items) = Property.get("items") {
						Row.Items = Some(Items.clone());
					}

					Configurations.push(Row);
				}
			}
		}

		if let Some(Value::Object(Defaults)) =
			Source.pointer("/contributes/configurationDefaults")
		{
			for (Key, Value) in Defaults {
				ConfigurationDefaults.push(ConfigurationDefaultRow {
					Key: Key.clone(),
					Value: Value.clone(),
				});
			}
		}

		if let Some(Value::Object(Containers)) =
			Source.pointer("/contributes/viewsContainers")
		{
			for (Location, Items) in Containers {
				for Entry in Items.as_array().map(Vec::as_slice).unwrap_or(&[])
				{
					let Some(ID) = Text(Entry, "id") else {
						continue;
					};

					ViewContainers.push(ViewContainerRow {
						ID,
						Location: Location.clone(),
						Title: Text(Entry, "title").unwrap_or_default(),
					});
				}
			}
		}

		if let Some(Value::Object(Groups)) =
			Source.pointer("/contributes/views")
		{
			for (Container, Items) in Groups {
				for Entry in Items.as_array().map(Vec::as_slice).unwrap_or(&[])
				{
					let Some(ID) = Text(Entry, "id") else {
						continue;
					};

					Views.push(ViewRow {
						Container: Container.clone(),
						ID,
						Name: Text(Entry, "name").unwrap_or_default(),
						When: Text(Entry, "when").unwrap_or_default(),
					});
				}
			}
		}

		for Entry in Array(&Contributes, "languages") {
			let Some(ID) = Text(Entry, "id") else {
				continue;
			};

			Languages.push(LanguageRow {
				Aliases: Strings(Entry, "aliases"),
				Extensions: Strings(Entry, "extensions"),
				FilenamePatterns: Strings(Entry, "filenamePatterns"),
				Filenames: Strings(Entry, "filenames"),
				ID,
				Mimetypes: Strings(Entry, "mimetypes"),
			});
		}

		for Entry in Array(&Contributes, "grammars") {
			let Language = Text(Entry, "language").unwrap_or_default();

			let ScopeName = Text(Entry, "scopeName").unwrap_or_default();

			let Path = Text(Entry, "path").unwrap_or_default();

			if Language.is_empty() && ScopeName.is_empty() && Path.is_empty() {
				continue;
			}

			Grammars.push(GrammarRow { Language, Path, ScopeName });
		}

		for (Kind, Section) in [
			("theme", "themes"),
			("iconTheme", "iconThemes"),
			("productIconTheme", "productIconThemes"),
		] {
			for Entry in Array(&Contributes, Section) {
				let ID = Text(Entry, "id").unwrap_or_else(|| {
					Text(Entry, "label").unwrap_or_default()
				});

				Themes.push(ThemeRow {
					ID,
					Kind: Kind.to_string(),
					Label: Text(Entry, "label").unwrap_or_default(),
					Path: Text(Entry, "path").unwrap_or_default(),
					UITheme: Text(Entry, "uiTheme").unwrap_or_default(),
				});
			}
		}
	}

	Commands.sort();

	Commands.dedup();

	Sections.sort_by(|A, B| A.Name.cmp(&B.Name));

	Configurations.sort_by(|A, B| A.Key.cmp(&B.Key));

	ConfigurationDefaults.sort_by(|A, B| A.Key.cmp(&B.Key));

	let mut Enabled: Vec<String> = match Source.get("enabledApiProposals") {
		Some(Value::Array(Items)) => {
			Items
				.iter()
				.filter_map(|Each| Each.as_str().map(str::to_string))
				.collect()
		},

		Some(Value::Object(Map)) => Map.keys().cloned().collect(),

		_ => Vec::new(),
	};

	Enabled.sort();

	Enabled.dedup();

	Manifest {
		ID,

		Publisher,

		Name,

		Version,

		DisplayName: Text(Source, "displayName"),

		Description: Text(Source, "description"),

		Main: Text(Source, "main"),

		Browser: Text(Source, "browser"),

		Engines: Source
			.get("engines")
			.cloned()
			.unwrap_or_else(|| json!({ "vscode": "*" })),

		Contributes,

		ActivationEvents: Declared,

		ImplicitActivationEvents: Implicit,

		NormalizedActivationEvents: Normalized,

		ExtensionDependencies: Strings(Source, "extensionDependencies"),

		ExtensionDependenciesDeclared: Source
			.get("extensionDependencies")
			.is_some(),

		ExtensionPack: Strings(Source, "extensionPack"),

		ExtensionPackDeclared: Source.get("extensionPack").is_some(),

		EnabledAPIProposals: Enabled,

		ModuleType: Text(Source, "type"),

		IsUnderDevelopment: Source
			.get("isUnderDevelopment")
			.and_then(Value::as_bool),

		Categories: OptionalStrings(Source, "categories"),

		Keywords: OptionalStrings(Source, "keywords"),

		Repository: OptionalValue(Source, "repository"),

		Bugs: OptionalValue(Source, "bugs"),

		Homepage: Text(Source, "homepage"),

		License: Text(Source, "license"),

		Icon: Text(Source, "icon"),

		AIKey: Text(Source, "aiKey"),

		ExtensionKind: OptionalValue(Source, "extensionKind"),

		Capabilities: OptionalValue(Source, "capabilities"),

		Preview: Source.get("preview").and_then(Value::as_bool),

		API: Text(Source, "api"),

		Commands,

		Menus,

		Keybindings,

		Configurations,

		ConfigurationDefaults,

		Views,

		ViewContainers,

		Languages,

		Grammars,

		Themes,

		Sections,

		SectionEntries,
	}
}

use serde_json::{Value, json};

use super::Activation::Implicit_Activation_Events::Fn as Implicit_Activation_Events;
use super::Activation::Normalized_Activation_Events::Fn as Normalized_Activation_Events;
use super::Manifest::Struct as Manifest;
use super::Raw::Array::Fn as Array;
use super::Raw::OptionalStrings::Fn as OptionalStrings;
use super::Raw::OptionalValue::Fn as OptionalValue;
use super::Raw::Strings::Fn as Strings;
use super::Raw::Text::Fn as Text;
use super::Row::ConfigurationDefaultRow::Struct as ConfigurationDefaultRow;
use super::Row::ConfigurationRow::Struct as ConfigurationRow;
use super::Row::GrammarRow::Struct as GrammarRow;
use super::Row::KeybindingRow::Struct as KeybindingRow;
use super::Row::LanguageRow::Struct as LanguageRow;
use super::Row::MenuRow::Struct as MenuRow;
use super::Row::SectionEntryRow::Struct as SectionEntryRow;
use super::Row::SectionRow::Struct as SectionRow;
use super::Row::ThemeRow::Struct as ThemeRow;
use super::Row::ViewContainerRow::Struct as ViewContainerRow;
use super::Row::ViewRow::Struct as ViewRow;
use super::Section::Section_Count::Fn as Section_Count;
use super::Section::Section_Entries::Fn as Section_Entries;
