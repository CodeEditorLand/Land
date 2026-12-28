//! # Hosted::ExtensionManifest: the one typed VS Code extension manifest parser and normalizer
//!
//! ## Contract
//!
//! - `Parse(<Directory>, &Value) -> Manifest`: reads one extension's
//!   `package.json` value once and derives its identity (`ID`, `Publisher`,
//!   `Name`, `Version`), runnable entries (`Main`, `Browser`), declared and
//!   normalized activation events, and typed contribution rows (`Commands`,
//!   `Menus`, `Keybindings`, `Configurations`, `ConfigurationDefaults`,
//!   `Views`, `ViewContainers`, `Languages`, `Grammars`, `Themes`, `Sections`).
//! - `Implicit_Activation_Events(&Value) -> Vec<String>` mirrors upstream
//!   `ImplicitActivationEvents`: every contributes extension point that
//!   registers an `activationEventsGenerator` yields its event (`onCommand:`,
//!   `onLanguage:` only with a language `configuration`, `onView:`,
//!   `onTerminalProfile:`, `onAuthenticationRequest:`, `onWalkthrough:`,
//!   `onCustomEditor:`, `onNotebookSerializer:`, `onRenderer:`, chat and
//!   language-model generators, and the rest of `Generator_Sections`).
//! - `Normalized_Activation_Events(<ID>, &Value, &[String]) -> Vec<String>` is
//!   the sorted union of the declared events (with `onUri` rewritten to
//!   `onUri:<lowercase extension id>`) and the implicit events; both are empty
//!   when the manifest has neither `main` nor `browser`.
//! - `ToFactRow(&Manifest, <Directory>) -> Value` projects the exact
//!   `Land.VSCodeContributions/1` manifest row Rest publishes.
//! - `Normalized(&Manifest) -> Value` and `ContributionRows(&Manifest) ->
//!   Value` project the typed rows into the camelCase wire shape Mountain's
//!   `ExtensionDescriptionStateDTO` and Cocoon's InitData consume; no consumer
//!   re-parses raw `package.json` or re-derives activation events.
//! - `Messages(&Value) -> Map`, `Resolve(&mut Value, &Map)`,
//!   `ResolveCounted(...)` and `ContainsPlaceholders(&Value)` own NLS
//!   flattening and `%key%` substitution for Rest and Mountain.
//! - `IsDeniedDirectory`, `IsTestOnlyExtension` and
//!   `IsShippedBuiltin(<Directory>, &[String], <Deny>, <TestOnly>) -> bool` are
//!   the one built-in inventory predicate shared by Rest's build-time manifest
//!   scan and Mountain's runtime scan; the policy lists stay owned by
//!   `Common::Probe::ExtensionScan::Deny`.
//! - Refuses nothing: a malformed or partial manifest yields the deterministic
//!   fallbacks upstream uses (publisher from directory, name from directory,
//!   version `0.0.0`, empty contribution rows).
//!
//! ## Limits
//!
//! - Pure value transformation; reading `package.json` / NLS files from disk
//!   stays with the scanner that owns the runtime IO path.
//! - `configurationDefaults` contributes no property definition row; it is
//!   projected to its own `ConfigurationDefaults` rows and counted in
//!   `Sections`.
//! - A menu entry without a `command` (a submenu-only entry) is counted in
//!   `Sections` but produces no menu row.

/// Schema tag of the normalized manifest projection.
pub const Schema:&str = "Land.ExtensionManifest/1";

/// The contributes sections whose upstream extension point registers an
/// `activationEventsGenerator` (`ImplicitActivationEvents.register`).
pub const Generator_Sections:&[&str] = &[
	"authentication",
	"chatContext",
	"chatOutputRenderers",
	"chatParticipants",
	"chatSessions",
	"commands",
	"customEditors",
	"debugVisualizers",
	"languageModelChatProviders",
	"languageModelTools",
	"languages",
	"linkPresentationProviders",
	"mcpServerDefinitionProviders",
	"notebookRenderer",
	"notebooks",
	"taskDefinitions",
	"terminal",
	"terminalQuickFixes",
	"views",
	"walkthroughs",
];

/// Whether `Name` is a top-level directory the scanner never treats as an
/// extension. The policy list is owned by the caller
/// (`Common::Probe::ExtensionScan::Deny::DenyList`).
pub fn IsDeniedDirectory(Name:&str, Deny:&[&str]) -> bool {
	Deny.iter().any(|Each| *Each == Name)
}

/// Whether `Name` is a test-harness-only extension directory. The policy list
/// is owned by the caller
/// (`Common::Probe::ExtensionScan::Deny::TestOnlyExtensions`).
pub fn IsTestOnlyExtension(Name:&str, TestOnly:&[&str]) -> bool {
	TestOnly.iter().any(|Each| *Each == Name)
}

/// Whether a built-in directory is shipped in the product inventory: not
/// denied, not hidden, not test-only and not excluded by the build.
pub fn IsShippedBuiltin(
	Directory:&str,
	Excluded:&[String],
	Deny:&[&str],
	TestOnly:&[&str],
) -> bool {
	!Directory.starts_with('.')
		&& !IsDeniedDirectory(Directory, Deny)
		&& !IsTestOnlyExtension(Directory, TestOnly)
		&& !Excluded.iter().any(|Each| Each == Directory)
}

/// One menu row from `contributes.menus`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct MenuRow {
	pub Command:String,
	pub Group:String,
	pub Menu:String,
	pub When:String,
}

/// One keybinding row from `contributes.keybindings`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct KeybindingRow {
	pub Command:String,
	pub Key:String,
	pub Platform:String,
	pub When:String,
}

/// One configuration property row from `contributes.configuration`.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct ConfigurationRow {
	pub Key:String,
	pub Type:String,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Default:Option<Value>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Description:Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub MarkdownDescription:Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Scope:Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Enum:Option<Value>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Tags:Option<Value>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Items:Option<Value>,
}

/// One language-scoped default row from `contributes.configurationDefaults`.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct ConfigurationDefaultRow {
	pub Key:String,
	pub Value:Value,
}

/// One view row from `contributes.views`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ViewRow {
	pub Container:String,
	pub ID:String,
	pub Name:String,
	pub When:String,
}

/// One view container row from `contributes.viewsContainers`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ViewContainerRow {
	pub ID:String,
	pub Location:String,
	pub Title:String,
}

/// One language row from `contributes.languages`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct LanguageRow {
	pub Aliases:Vec<String>,
	pub Extensions:Vec<String>,
	pub FilenamePatterns:Vec<String>,
	pub Filenames:Vec<String>,
	pub ID:String,
}

/// One grammar row from `contributes.grammars`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct GrammarRow {
	pub Language:String,
	pub Path:String,
	pub ScopeName:String,
}

/// One theme row from `contributes.themes` / `iconThemes` /
/// `productIconThemes`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ThemeRow {
	pub ID:String,
	pub Kind:String,
	pub Label:String,
	pub Path:String,
	pub UITheme:String,
}

/// One contributes section count.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct SectionRow {
	pub Count:usize,
	pub Name:String,
}

/// One parsed and normalized extension manifest.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Manifest {
	pub ID:String,
	pub Publisher:String,
	pub Name:String,
	pub Version:String,
	pub DisplayName:Option<String>,
	pub Description:Option<String>,
	pub Main:Option<String>,
	pub Browser:Option<String>,
	pub Engines:Value,
	pub Contributes:Value,
	pub ActivationEvents:Vec<String>,
	pub ImplicitActivationEvents:Vec<String>,
	pub NormalizedActivationEvents:Vec<String>,
	pub ExtensionDependencies:Vec<String>,
	pub ExtensionPack:Vec<String>,
	pub EnabledAPIProposals:Vec<String>,
	pub Commands:Vec<String>,
	pub Menus:Vec<MenuRow>,
	pub Keybindings:Vec<KeybindingRow>,
	pub Configurations:Vec<ConfigurationRow>,
	pub ConfigurationDefaults:Vec<ConfigurationDefaultRow>,
	pub Views:Vec<ViewRow>,
	pub ViewContainers:Vec<ViewContainerRow>,
	pub Languages:Vec<LanguageRow>,
	pub Grammars:Vec<GrammarRow>,
	pub Themes:Vec<ThemeRow>,
	pub Sections:Vec<SectionRow>,
}

fn Text(Value:&Value, Key:&str) -> Option<String> {
	Value
		.get(Key)
		.and_then(|Each| Each.as_str())
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
}

fn Strings(Value:&Value, Key:&str) -> Vec<String> {
	let mut Out:Vec<String> = Value
		.get(Key)
		.and_then(|Each| Each.as_array())
		.map(|Items| {
			Items
				.iter()
				.filter_map(|Each| Each.as_str().map(str::to_string))
				.collect()
		})
		.unwrap_or_default();

	Out.sort();

	Out.dedup();

	Out
}

fn Array<'a>(Value:&'a Value, Key:&str) -> &'a [Value] {
	Value
		.get(Key)
		.and_then(|Each| Each.as_array())
		.map(Vec::as_slice)
		.unwrap_or(&[])
}

/// Whether the manifest has a runnable entry (`main` or `browser`). Upstream
/// returns no activation events at all when both are absent.
fn Runnable(Manifest:&Value) -> bool {
	["main", "browser"].iter().any(|Key| {
		Manifest.get(*Key).map(|Each| !Each.is_null()).unwrap_or(false)
	})
}

/// `<Prefix><Field>` for every array entry of `Section` whose field is a
/// non-empty string.
fn Event_Strings(
	Contributes:&Value,
	Section:&str,
	Field:&str,
	Prefix:&str,
) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	for Entry in Array(Contributes, Section) {
		if let Some(Value) = Text(Entry, Field) {
			Out.push(format!("{Prefix}{Value}"));
		}
	}

	Out
}

/// Derive the implicit activation events from one manifest's `contributes`,
/// following upstream's registered generators and the `main`/`browser` gate.
pub fn Implicit_Activation_Events(Manifest:&Value) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	if !Runnable(Manifest) {
		return Out;
	}

	let Contributes_Value = Manifest.get("contributes").unwrap_or(&Value::Null);

	for (Section, Field, Prefix) in [
		("commands", "command", "onCommand:"),
		("authentication", "id", "onAuthenticationRequest:"),
		("walkthroughs", "id", "onWalkthrough:"),
		("customEditors", "viewType", "onCustomEditor:"),
		("debugVisualizers", "id", "onDebugVisualizer:"),
		("terminalQuickFixes", "id", "onTerminalQuickFixRequest:"),
		("taskDefinitions", "type", "onTaskType:"),
		("notebooks", "type", "onNotebookSerializer:"),
		("notebookRenderer", "id", "onRenderer:"),
		("chatOutputRenderers", "viewType", "onChatOutputRenderer:"),
		("chatParticipants", "id", "onChatParticipant:"),
		("chatSessions", "type", "onChatSession:"),
		("chatContext", "id", "onChatContextProvider:"),
		(
			"languageModelChatProviders",
			"vendor",
			"onLanguageModelChatProvider:",
		),
		("languageModelTools", "name", "onLanguageModelTool:"),
		("mcpServerDefinitionProviders", "id", "onMcpCollection:"),
		("linkPresentationProviders", "id", "onLinkPresentation:"),
	] {
		Out.extend(Event_Strings(Contributes_Value, Section, Field, Prefix));
	}

	// Languages activate only when they also contribute a `configuration`.
	for Entry in Array(Contributes_Value, "languages") {
		let Configured = Entry
			.get("configuration")
			.map(|Each| {
				!Each.is_null()
					&& !Each.as_str().map(str::is_empty).unwrap_or(false)
			})
			.unwrap_or(false);

		if let (Some(ID), true) = (Text(Entry, "id"), Configured) {
			Out.push(format!("onLanguage:{ID}"));
		}
	}

	// Views are grouped by container: contributes.views.<container>[].id.
	if let Some(Value::Object(Groups)) = Contributes_Value.get("views") {
		for Items in Groups.values() {
			for Entry in Items.as_array().map(Vec::as_slice).unwrap_or(&[]) {
				if let Some(ID) = Text(Entry, "id") {
					Out.push(format!("onView:{ID}"));
				}
			}
		}
	}

	// Terminal profiles live under contributes.terminal.profiles[].id; the
	// terminal contribution may be a single object or an array of them.
	let Terms:Vec<&Value> = match Contributes_Value.get("terminal") {
		Some(Value::Array(Items)) => Items.iter().collect(),

		Some(Node @ Value::Object(_)) => vec![Node],

		_ => Vec::new(),
	};

	for Term in Terms {
		for Profile in Array(Term, "profiles") {
			let ID = Profile
				.as_str()
				.map(str::to_string)
				.or_else(|| Text(Profile, "id"));

			if let Some(ID) = ID {
				Out.push(format!("onTerminalProfile:{ID}"));
			}
		}
	}

	Out.sort();

	Out.dedup();

	Out
}

/// Declared events (with `onUri` rewritten to the extension-scoped form) plus
/// the implicit events, sorted and deduplicated. Empty when the manifest has
/// neither `main` nor `browser`, matching upstream's reader.
pub fn Normalized_Activation_Events(
	ID:&str,
	Manifest:&Value,
	Implicit:&[String],
) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	if !Runnable(Manifest) {
		return Out;
	}

	for Event in Strings(Manifest, "activationEvents") {
		if Event == "onUri" {
			Out.push(format!("onUri:{}", ID.to_ascii_lowercase()));
		} else {
			Out.push(Event);
		}
	}

	Out.extend(Implicit.iter().cloned());

	Out.sort();

	Out.dedup();

	Out
}

/// Parse one extension's manifest value into the typed, normalized form.
pub fn Parse(Directory:&str, Source:&Value) -> Manifest {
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

	let mut Commands:Vec<String> = Vec::new();

	let mut Menus:Vec<MenuRow> = Vec::new();

	let mut Keybindings:Vec<KeybindingRow> = Vec::new();

	let mut ConfigurationDefaults:Vec<ConfigurationDefaultRow> = Vec::new();

	let mut Configurations:Vec<ConfigurationRow> = Vec::new();

	let mut Views:Vec<ViewRow> = Vec::new();

	let mut ViewContainers:Vec<ViewContainerRow> = Vec::new();

	let mut Languages:Vec<LanguageRow> = Vec::new();

	let mut Grammars:Vec<GrammarRow> = Vec::new();

	let mut Themes:Vec<ThemeRow> = Vec::new();

	let mut Sections:Vec<SectionRow> = Vec::new();

	if let Some(Map) = Contributes.as_object() {
		for (Section, Value) in Map {
			let Count = match Value {
				Value::Array(Items) => Items.len(),

				Value::Object(Entries) => Entries.len(),

				_ => 1,
			};

			Sections.push(SectionRow { Count, Name:Section.clone() });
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
						Group:Text(Entry, "group").unwrap_or_default(),
						Menu:Menu.clone(),
						When:Text(Entry, "when").unwrap_or_default(),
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
						Command:Command.clone(),
						Key,
						Platform:Platform.to_string(),
						When:When.clone(),
					});
				}
			}
		}

		let mut Nodes:Vec<&Value> = Vec::new();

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
						Key:Key.clone(),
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
					Key:Key.clone(),
					Value:Value.clone(),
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
						Location:Location.clone(),
						Title:Text(Entry, "title").unwrap_or_default(),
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
						Container:Container.clone(),
						ID,
						Name:Text(Entry, "name").unwrap_or_default(),
						When:Text(Entry, "when").unwrap_or_default(),
					});
				}
			}
		}

		for Entry in Array(&Contributes, "languages") {
			let Some(ID) = Text(Entry, "id") else {
				continue;
			};

			Languages.push(LanguageRow {
				Aliases:Strings(Entry, "aliases"),
				Extensions:Strings(Entry, "extensions"),
				FilenamePatterns:Strings(Entry, "filenamePatterns"),
				Filenames:Strings(Entry, "filenames"),
				ID,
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
					Kind:Kind.to_string(),
					Label:Text(Entry, "label").unwrap_or_default(),
					Path:Text(Entry, "path").unwrap_or_default(),
					UITheme:Text(Entry, "uiTheme").unwrap_or_default(),
				});
			}
		}
	}

	Commands.sort();

	Commands.dedup();

	Sections.sort_by(|A, B| A.Name.cmp(&B.Name));

	Configurations.sort_by(|A, B| A.Key.cmp(&B.Key));

	ConfigurationDefaults.sort_by(|A, B| A.Key.cmp(&B.Key));

	let mut Enabled:Vec<String> = match Source.get("enabledApiProposals") {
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
		DisplayName:Text(Source, "displayName"),
		Description:Text(Source, "description"),
		Main:Text(Source, "main"),
		Browser:Text(Source, "browser"),
		Engines:Source
			.get("engines")
			.cloned()
			.unwrap_or_else(|| json!({ "vscode": "*" })),
		Contributes,
		ActivationEvents:Declared,
		ImplicitActivationEvents:Implicit,
		NormalizedActivationEvents:Normalized,
		ExtensionDependencies:Strings(Source, "extensionDependencies"),
		ExtensionPack:Strings(Source, "extensionPack"),
		EnabledAPIProposals:Enabled,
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
	}
}

/// Project the typed manifest into the exact `Land.VSCodeContributions/1`
/// manifest row Rest publishes.
pub fn ToFactRow(Manifest:&Manifest, Directory:&str) -> Value {
	json!({
		"ActivationEvents": &Manifest.ActivationEvents,
		"Browser": Manifest.Browser.clone().unwrap_or_default(),
		"Commands": &Manifest.Commands,
		"ConfigurationDefaults": &Manifest.ConfigurationDefaults,
		"Configurations": &Manifest.Configurations,
		"Directory": Directory,
		"EnabledAPIProposals": &Manifest.EnabledAPIProposals,
		"ExtensionDependencies": &Manifest.ExtensionDependencies,
		"ExtensionPack": &Manifest.ExtensionPack,
		"Grammars": &Manifest.Grammars,
		"ID": &Manifest.ID,
		"ImplicitActivationEvents": &Manifest.ImplicitActivationEvents,
		"Keybindings": &Manifest.Keybindings,
		"Languages": &Manifest.Languages,
		"Main": Manifest.Main.clone().unwrap_or_default(),
		"Menus": &Manifest.Menus,
		"NormalizedActivationEvents": &Manifest.NormalizedActivationEvents,
		"Sections": &Manifest.Sections,
		"Themes": &Manifest.Themes,
		"Version": &Manifest.Version,
		"ViewContainers": &Manifest.ViewContainers,
		"Views": &Manifest.Views,
	})
}

/// Project the normalized activation and contribution rows onto the camelCase
/// wire boundary Mountain and Cocoon consume.
pub fn ContributionRows(Manifest:&Manifest) -> Value {
	json!({
		"activationEvents": &Manifest.NormalizedActivationEvents,
		"declaredActivationEvents": &Manifest.ActivationEvents,
		"implicitActivationEvents": &Manifest.ImplicitActivationEvents,
		"commands": &Manifest.Commands,
		"menus": &Manifest.Menus,
		"keybindings": &Manifest.Keybindings,
		"configurations": &Manifest.Configurations,
		"configurationDefaults": &Manifest.ConfigurationDefaults,
		"views": &Manifest.Views,
		"viewContainers": &Manifest.ViewContainers,
		"languages": &Manifest.Languages,
		"grammars": &Manifest.Grammars,
		"themes": &Manifest.Themes,
		"sections": &Manifest.Sections,
	})
}

/// Project the typed manifest into the camelCase normalized extension row
/// (identity, entries, activation events, contributions) used by generated
/// rows and the Cocoon InitData boundary.
pub fn Normalized(Manifest:&Manifest) -> Value {
	json!({
		"activationEvents": &Manifest.NormalizedActivationEvents,
		"browser": &Manifest.Browser,
		"contributes": &Manifest.Contributes,
		"contributionRows": ContributionRows(Manifest),
		"declaredActivationEvents": &Manifest.ActivationEvents,
		"description": Manifest.Description.clone().unwrap_or_default(),
		"displayName": Manifest.DisplayName.clone().unwrap_or_else(|| Manifest.Name.clone()),
		"enabledApiProposals": &Manifest.EnabledAPIProposals,
		"engines": &Manifest.Engines,
		"extensionDependencies": &Manifest.ExtensionDependencies,
		"extensionPack": &Manifest.ExtensionPack,
		"identifier": { "_lower": Manifest.ID.to_lowercase(), "value": &Manifest.ID },
		"implicitActivationEvents": &Manifest.ImplicitActivationEvents,
		"main": &Manifest.Main,
		"name": &Manifest.Name,
		"publisher": &Manifest.Publisher,
		"schema": Schema,
		"version": &Manifest.Version,
	})
}

/// Flatten `package.nls.json` into `key -> message`, accepting a string or a
/// `{ "message": ... }` entry.
pub fn Messages(Source:&Value) -> Map<String, Value> {
	let mut Out = Map::new();

	if let Some(Each) = Source.as_object() {
		for (Key, Value) in Each {
			let Message = match Value {
				Value::String(Text) => Some(Text.clone()),

				Value::Object(Object) => {
					Object
						.get("message")
						.and_then(Value::as_str)
						.map(str::to_string)
				},

				_ => None,
			};

			if let Some(Message) = Message {
				Out.insert(Key.clone(), Value::String(Message));
			}
		}
	}

	Out
}

/// Whether any string anywhere in `Value` is a `%placeholder%` key.
pub fn ContainsPlaceholders(Value:&Value) -> bool {
	match Value {
		Value::String(Text) => {
			Text.len() >= 2
				&& Text.starts_with('%')
				&& Text.ends_with('%')
				&& !Text[1..Text.len() - 1].contains('%')
		},

		Value::Array(Items) => Items.iter().any(ContainsPlaceholders),

		Value::Object(Object) => Object.values().any(ContainsPlaceholders),

		_ => false,
	}
}

/// Replace `%key%` string values anywhere in the manifest tree, leaving an
/// unknown key or a non-string message unchanged.
pub fn Resolve(Value:&mut Value, NLS:&Map<String, Value>) {
	let mut Replaced = 0u32;

	let mut Unresolved = 0u32;

	ResolveCounted(Value, NLS, &mut Replaced, &mut Unresolved);
}

/// Replace `%key%` string values and count substitutions and unresolved keys.
pub fn ResolveCounted(
	Value:&mut Value,
	NLS:&Map<String, Value>,
	Replaced:&mut u32,
	Unresolved:&mut u32,
) {
	match Value {
		Value::String(Text) => {
			if Text.len() >= 2 && Text.starts_with('%') && Text.ends_with('%') {
				let Key = &Text[1..Text.len() - 1];

				if !Key.is_empty() && !Key.contains('%') {
					match NLS.get(Key).and_then(|Each| Each.as_str()) {
						Some(Message) => {
							*Text = Message.to_string();

							*Replaced += 1;
						},

						None => {
							*Unresolved += 1;
						},
					}
				}
			}
		},

		Value::Array(Items) => {
			for Item in Items {
				ResolveCounted(Item, NLS, Replaced, Unresolved);
			}
		},

		Value::Object(Object) => {
			for (_, Field) in Object {
				ResolveCounted(Field, NLS, Replaced, Unresolved);
			}
		},

		_ => {},
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	fn Sample() -> Value {
		json!({
			"activationEvents": ["onUri", "onDebugResolve:node"],
			"contributes": {
				"authentication": [{"id": "auth.a"}],
				"chatContext": [{"id": "chat.context"}],
				"chatOutputRenderers": [{"viewType": "chat.output"}],
				"chatParticipants": [{"id": "chat.participant"}],
				"chatSessions": [{"type": "chat.session"}],
				"commands": [{"command": "test.cmd", "title": "%title%"}],
				"configuration": {
					"properties": {
						"test.enabled": {
							"type": "boolean",
							"default": true,
							"description": "Enable test"
						}
					}
				},
				"configurationDefaults": {"[typescript]": {"test.enabled": false}},
				"customEditors": [{"viewType": "editor.custom"}],
				"debugVisualizers": [{"id": "debug.visualizer"}],
				"keybindings": [{"command": "test.cmd", "key": "ctrl+alt+t", "mac": "cmd+alt+t"}],
				"languageModelChatProviders": [{"vendor": "vendor.a"}],
				"languageModelTools": [{"name": "tool.a"}],
				"languages": [
					{"configuration": "./language-configuration.json", "id": "lang.configured"},
					{"id": "lang.bare"}
				],
				"linkPresentationProviders": [{"id": "link.a"}],
				"mcpServerDefinitionProviders": [{"id": "mcp.a"}],
				"menus": {"commandPalette": [{"command": "test.cmd", "when": "true"}]},
				"notebookRenderer": [{"id": "renderer.a"}],
				"notebooks": [{"type": "notebook.a"}],
				"taskDefinitions": [{"type": "task.a"}],
				"terminal": {
					"profiles": [
						{"id": "extension.js-debug.debugTerminal"},
						{"title": "missing id"}
					]
				},
				"terminalQuickFixes": [{"id": "quickfix.a"}],
				"views": {"explorer": [{"id": "view.a", "name": "View A"}]},
				"viewsContainers": {"activitybar": [{"id": "container.a", "title": "A"}]},
				"walkthroughs": [{"id": "walkthrough.a"}]
			},
			"description": "Sample",
			"displayName": "Sample Extension",
			"enabledApiProposals": ["workspaceFolderLocations"],
			"engines": {"vscode": "^1.80.0"},
			"extensionDependencies": ["vscode.other"],
			"extensionPack": [],
			"main": "./out/main.js",
			"name": "ext",
			"publisher": "test",
			"version": "1.2.3"
		})
	}

	#[test]
	fn derives_implicit_events_from_every_generator_section() {
		let Manifest = Sample();

		let Implicit = Implicit_Activation_Events(&Manifest);

		for Event in [
			"onAuthenticationRequest:auth.a",
			"onChatContextProvider:chat.context",
			"onChatOutputRenderer:chat.output",
			"onChatParticipant:chat.participant",
			"onChatSession:chat.session",
			"onCommand:test.cmd",
			"onCustomEditor:editor.custom",
			"onDebugVisualizer:debug.visualizer",
			"onLanguageModelChatProvider:vendor.a",
			"onLanguageModelTool:tool.a",
			"onLanguage:lang.configured",
			"onLinkPresentation:link.a",
			"onMcpCollection:mcp.a",
			"onRenderer:renderer.a",
			"onNotebookSerializer:notebook.a",
			"onTaskType:task.a",
			"onTerminalProfile:extension.js-debug.debugTerminal",
			"onTerminalQuickFixRequest:quickfix.a",
			"onView:view.a",
			"onWalkthrough:walkthrough.a",
		] {
			assert!(
				Implicit.iter().any(|Each| Each == Event),
				"missing implicit event {Event}"
			);
		}

		assert!(
			!Implicit.iter().any(|Each| Each == "onLanguage:lang.bare"),
			"a language without `configuration` has no implicit activation event"
		);

		let Normalized =
			Normalized_Activation_Events("test.ext", &Manifest, &Implicit);

		assert!(Normalized.iter().any(|Each| Each == "onUri:test.ext"));

		assert!(Normalized.iter().any(|Each| Each == "onDebugResolve:node"));

		assert!(Normalized.iter().any(|Each| {
			Each == "onTerminalProfile:extension.js-debug.debugTerminal"
		}));
	}

	#[test]
	fn non_runnable_manifests_have_no_activation_events() {
		let Manifest = json!({
			"activationEvents": ["*"],
			"contributes": {
				"commands": [{"command": "test.cmd"}],
				"terminal": {"profiles": [{"id": "profile.a"}]}
			},
			"name": "declarative",
			"publisher": "test"
		});

		assert!(Implicit_Activation_Events(&Manifest).is_empty());

		assert!(
			Normalized_Activation_Events(
				"test.declarative",
				&Manifest,
				&Implicit_Activation_Events(&Manifest)
			)
			.is_empty()
		);
	}

	#[test]
	fn parses_identity_contributions_and_wire_rows() {
		let Parsed = Parse("ext", &Sample());

		assert_eq!(Parsed.ID, "test.ext");

		assert_eq!(Parsed.Publisher, "test");

		assert_eq!(Parsed.Name, "ext");

		assert_eq!(Parsed.Version, "1.2.3");

		assert_eq!(Parsed.Main.as_deref(), Some("./out/main.js"));

		assert_eq!(Parsed.Commands, vec!["test.cmd".to_string()]);

		assert_eq!(Parsed.Menus.len(), 1);

		assert_eq!(Parsed.Menus[0].Menu, "commandPalette");

		assert_eq!(Parsed.Keybindings.len(), 2);

		assert_eq!(Parsed.Configurations.len(), 1);

		assert_eq!(Parsed.Configurations[0].Key, "test.enabled");

		assert_eq!(Parsed.ConfigurationDefaults.len(), 1);

		assert_eq!(Parsed.Views.len(), 1);

		assert_eq!(Parsed.ViewContainers.len(), 1);

		assert_eq!(Parsed.Languages.len(), 2);

		assert_eq!(
			Parsed.EnabledAPIProposals,
			vec!["workspaceFolderLocations".to_string()]
		);

		assert_eq!(Parsed.Sections.len(), 25);

		let Row = ToFactRow(&Parsed, "ext");

		assert_eq!(Row["ID"], "test.ext");

		assert_eq!(Row["Version"], "1.2.3");

		assert_eq!(Row["Main"], "./out/main.js");

		assert_eq!(Row["Browser"], "");

		assert_eq!(Row["Commands"], json!(["test.cmd"]));

		assert_eq!(
			Row["NormalizedActivationEvents"]
				.as_array()
				.expect("normalized activation events")
				.iter()
				.any(|Each| {
					Each == "onTerminalProfile:extension.js-debug.debugTerminal"
				}),
			true
		);

		let Wire = Normalized(&Parsed);

		assert_eq!(Wire["schema"], Schema);

		assert_eq!(Wire["identifier"]["value"], "test.ext");

		assert_eq!(Wire["identifier"]["_lower"], "test.ext");

		assert_eq!(Wire["displayName"], "Sample Extension");

		assert_eq!(Wire["contributionRows"]["commands"], json!(["test.cmd"]));

		assert_eq!(Wire["activationEvents"], Row["NormalizedActivationEvents"]);
	}

	#[test]
	fn falls_back_to_directory_identity_and_resolves_nls() {
		let Parsed = Parse("acme.widget", &json!({}));

		assert_eq!(Parsed.ID, "acme.widget");

		assert_eq!(Parsed.Publisher, "acme");

		assert_eq!(Parsed.Name, "widget");

		assert_eq!(Parsed.Version, "0.0.0");

		let NLS = Messages(&json!({
			"title": "Widget",
			"object": {"message": "Object Title"},
			"ignored": 42
		}));

		let mut Manifest =
			json!({"displayName": "%title%", "other": "%missing%"});

		Resolve(&mut Manifest, &NLS);

		assert_eq!(Manifest["displayName"], "Widget");

		assert_eq!(Manifest["other"], "%missing%");

		assert!(ContainsPlaceholders(&json!({"a": ["%key%"]})));

		assert!(!ContainsPlaceholders(&json!({"a": ["plain"]})));
	}

	#[test]
	fn inventory_policy_classifies_builtins_consistently() {
		let Deny = ["types", "out", "node_modules"];

		let TestOnly = ["vscode-api-tests", "vscode-test-resolver"];

		assert!(IsDeniedDirectory("types", &Deny));

		assert!(!IsDeniedDirectory("git", &Deny));

		assert!(IsTestOnlyExtension("vscode-test-resolver", &TestOnly));

		assert!(IsTestOnlyExtension("vscode-api-tests", &TestOnly));

		assert!(!IsTestOnlyExtension("git", &TestOnly));

		let Excluded = vec!["copilot".to_string()];

		assert!(!IsShippedBuiltin("copilot", &Excluded, &Deny, &TestOnly));

		assert!(!IsShippedBuiltin(
			"vscode-test-resolver",
			&Excluded,
			&Deny,
			&TestOnly
		));

		assert!(!IsShippedBuiltin("types", &Excluded, &Deny, &TestOnly));

		assert!(IsShippedBuiltin("git", &Excluded, &Deny, &TestOnly));
	}

	fn Editor() -> std::path::PathBuf {
		std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
			.join("../../Dependency/Microsoft/Dependency/Editor")
	}

	#[test]
	fn generator_sections_cover_every_upstream_activation_events_generator() {
		let Source = Editor().join("src/vs");

		let mut Pending = vec![Source];

		let mut Found:std::collections::BTreeSet<String> =
			std::collections::BTreeSet::new();

		while let Some(Directory) = Pending.pop() {
			let Ok(Entries) = std::fs::read_dir(&Directory) else {
				continue;
			};

			for Entry in Entries.flatten() {
				let Path = Entry.path();

				if Path.is_dir() {
					Pending.push(Path);
				} else if Path.extension().and_then(|Each| Each.to_str())
					== Some("ts")
				{
					let Ok(Text) = std::fs::read_to_string(&Path) else {
						continue;
					};

					let Lines:Vec<&str> = Text.lines().collect();

					for (Index, Line) in Lines.iter().enumerate() {
						if !Line.contains("activationEventsGenerator:") {
							continue;
						}

						for Previous in Lines[..Index].iter().rev() {
							if let Some(Rest) =
								Previous.split("extensionPoint:").nth(1)
							{
								let Trimmed = Rest.trim_start();

								let Quoted = Trimmed
									.strip_prefix('\'')
									.or_else(|| Trimmed.strip_prefix('"'));

								if let Some(Key) = Quoted.and_then(|Each| {
									Each.split(|Character| {
										Character == '\'' || Character == '"'
									})
									.next()
								}) {
									Found.insert(Key.to_string());

									break;
								}
							}
						}
					}
				}
			}
		}

		let Declared:std::collections::BTreeSet<String> =
			Generator_Sections.iter().map(|Each| Each.to_string()).collect();

		assert_eq!(
			Found, Declared,
			"Hosted::ExtensionManifest must cover every upstream implicit activation-event generator"
		);
	}
}

use serde::Serialize;
use serde_json::{Map, Value, json};
