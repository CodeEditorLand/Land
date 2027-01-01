//! # Hosted::ExtensionManifest: the one typed VS Code extension manifest parser and normalizer
//!
//! ## Contract
//!
//! - `Parse(<Directory>, &Value) -> Manifest`: reads one extension's
//!   `package.json` value once and derives its identity (`ID`, `Publisher`,
//!   `Name`, `Version`), runnable entries (`Main`, `Browser`), declared and
//!   normalized activation events, and typed contribution rows (`Commands`,
//!   `Menus`, `Keybindings`, `Configurations`, `ConfigurationDefaults`,
//!   `Views`, `ViewContainers`, `Languages`, `Grammars`, `Themes`, `Sections`)
//!   and one typed `SectionEntries` row for every declared contributes entry
//!   (section, group, index, extracted identifier and verbatim value).
//! - `ContributionSection` is the closed classification of every upstream
//!   `contributes` key, keyed by the contributes key (not the registered
//!   extension point id): `Route()` names typed-row sections versus raw
//!   stock pass-through sections. `Section_Entries` and `Validate_Sections`
//!   project and validate the section entry rows, failing unknown sections and
//!   per-section count mismatches instead of dropping them from coverage.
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
//! - `Normalized(&Manifest) -> Value` projects the typed manifest into the one
//!   cross-Element boundary row tagged `Land.ExtensionManifest/1` (identity,
//!   entries, engines, contributes, activation events, typed contribution rows
//!   and every manifest metadata field Mountain's
//!   `ExtensionDescriptionStateDTO` and Cocoon's InitData carry);
//!   `ParseNormalized(&Value) -> Option<Manifest>` is the inverse for a
//!   boundary row, so caches and scanners consume the typed row instead of
//!   rehydrating raw `package.json` values. `ContributionRows(&Manifest) ->
//!   Value` projects the camelCase contribution rows embedded in the boundary.
//! - `Messages(&Value) -> Map`, `Resolve(&mut Value, &Map)`,
//!   `ResolveCounted(...)` and `ContainsPlaceholders(&Value)` own NLS
//!   flattening and `%key%` substitution for Rest and Mountain.
//! - `IsDeniedDirectory`, `IsTestOnlyExtension` and
//!   `IsIncludedBuiltin(<Directory>, &[String], <Deny>, <TestOnly>,
//!   <IncludeTestOnly>) -> bool` are the one built-in inventory predicate
//!   shared by Rest's build-time manifest scan and Mountain's runtime scan;
//!   `IsShippedBuiltin` is the Test-off default. The policy lists stay owned by
//!   `Common::Probe::ExtensionScan::Deny`.
//! - Refuses nothing: a malformed or partial manifest yields the deterministic
//!   fallbacks upstream uses (publisher from directory, name from directory,
//!   version `0.0.0`, empty contribution rows).
//!
//! ## Limits
//!
//! - Pure value transformation; reading `package.json` / NLS files from disk
//!   stays with the scanner that owns the runtime IO path. `Parse` itself never
//!   refuses an unknown section; the Rest fact gate calls `Validate_Sections`
//!   so the fact fails explicitly.
//! - `configurationDefaults` contributes no property definition row; it is
//!   projected to its own `ConfigurationDefaults` rows and counted in
//!   `Sections`.
//! - A menu entry without a `command` (a submenu-only entry) is counted in
//!   `Sections` but produces no menu row.

/// Schema tag of the normalized manifest projection.
pub const Schema: &str = "Land.ExtensionManifest/1";

/// The contributes sections whose upstream extension point registers an
/// `activationEventsGenerator` (`ImplicitActivationEvents.register`).
pub const Generator_Sections: &[&str] = &[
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

/// How Land delivers one `contributes` section: either the section has a typed
/// row family compiled into a runtime owner, or only the raw `contributes`
/// pass-through reaches the stock extension point that owns it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContributionSectionRoute {

	/// Typed rows exist for the section (and the raw contributes still reaches
	/// the stock extension point unchanged).
	Typed,

	/// No typed row family is compiled; the stock extension point processes the
	/// raw `contributes` entry directly.
	Stock,
}

/// The closed set of `contributes` section keys the pinned upstream extension
/// manifests declare. Keyed by the manifest `contributes` key itself: the key
/// is an external upstream contract, and the set differs from the registered
/// extension point ids (`Store::Interface::ExtensionPoint`), so classification
/// uses the contributes key. An unclassified section fails the contribution
/// fact gate instead of disappearing from coverage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ContributionSection {

	Authentication,

	Breakpoints,

	ChatAgents,

	ChatOutputRenderers,

	ChatParticipants,

	ChatPromptFiles,

	ChatSessions,

	ChatSkills,

	ChatViewsWelcome,

	Colors,

	Commands,

	Configuration,

	ConfigurationDefaults,

	ContinueEditSession,

	CustomEditors,

	Debuggers,

	Grammars,

	HTMLLanguageParticipants,

	IconFonts,

	Icons,

	IconThemes,

	InteractiveSession,

	JSONValidation,

	JSONValidationRegistry,

	Keybindings,

	LanguageModelChatProviders,

	LanguageModelTools,

	LanguageModelToolSets,

	Languages,

	LinkPresentationProviders,

	MarkdownCodeBlockEditorProviders,

	MarkdownMarkdownItPlugins,

	MarkdownPreviewScripts,

	MarkdownPreviewStyles,

	MCPServerDefinitionProviders,

	Menus,

	NotebookRenderer,

	Notebooks,

	ProblemMatchers,

	ProblemPatterns,

	ProductIconThemes,

	ResourceLabelFormatters,

	SemanticTokenModifiers,

	SemanticTokenScopes,

	SemanticTokenTypes,

	Snippets,

	StatusBarItems,

	Submenus,

	TaskDefinitions,

	Terminal,

	TerminalQuickFixes,

	Themes,

	TypeScriptServerPlugins,

	Views,

	ViewsContainers,

	ViewsWelcome,

	Walkthroughs,
}

impl ContributionSection {

	/// Every classified contributes section key, sorted by key.
	pub const All: &'static [ContributionSection] = &[
		Self::Authentication,

		Self::Breakpoints,

		Self::ChatAgents,

		Self::ChatOutputRenderers,

		Self::ChatParticipants,

		Self::ChatPromptFiles,

		Self::ChatSessions,

		Self::ChatSkills,

		Self::ChatViewsWelcome,

		Self::Colors,

		Self::Commands,

		Self::Configuration,

		Self::ConfigurationDefaults,

		Self::ContinueEditSession,

		Self::CustomEditors,

		Self::Debuggers,

		Self::Grammars,

		Self::HTMLLanguageParticipants,

		Self::IconFonts,

		Self::Icons,

		Self::IconThemes,

		Self::InteractiveSession,

		Self::JSONValidation,

		Self::JSONValidationRegistry,

		Self::Keybindings,

		Self::LanguageModelChatProviders,

		Self::LanguageModelTools,

		Self::LanguageModelToolSets,

		Self::Languages,

		Self::LinkPresentationProviders,

		Self::MarkdownCodeBlockEditorProviders,

		Self::MarkdownMarkdownItPlugins,

		Self::MarkdownPreviewScripts,

		Self::MarkdownPreviewStyles,

		Self::MCPServerDefinitionProviders,

		Self::Menus,

		Self::NotebookRenderer,

		Self::Notebooks,

		Self::ProblemMatchers,

		Self::ProblemPatterns,

		Self::ProductIconThemes,

		Self::ResourceLabelFormatters,

		Self::SemanticTokenModifiers,

		Self::SemanticTokenScopes,

		Self::SemanticTokenTypes,

		Self::Snippets,

		Self::StatusBarItems,

		Self::Submenus,

		Self::TaskDefinitions,

		Self::Terminal,

		Self::TerminalQuickFixes,

		Self::Themes,

		Self::TypeScriptServerPlugins,

		Self::Views,

		Self::ViewsContainers,

		Self::ViewsWelcome,

		Self::Walkthroughs,
	];

	/// The upstream manifest `contributes` key this variant classifies.
	pub fn Key(self) -> &'static str {
		match self {
			Self::Authentication => "authentication",

			Self::Breakpoints => "breakpoints",

			Self::ChatAgents => "chatAgents",

			Self::ChatOutputRenderers => "chatOutputRenderers",

			Self::ChatParticipants => "chatParticipants",

			Self::ChatPromptFiles => "chatPromptFiles",

			Self::ChatSessions => "chatSessions",

			Self::ChatSkills => "chatSkills",

			Self::ChatViewsWelcome => "chatViewsWelcome",

			Self::Colors => "colors",

			Self::Commands => "commands",

			Self::Configuration => "configuration",

			Self::ConfigurationDefaults => "configurationDefaults",

			Self::ContinueEditSession => "continueEditSession",

			Self::CustomEditors => "customEditors",

			Self::Debuggers => "debuggers",

			Self::Grammars => "grammars",

			Self::HTMLLanguageParticipants => "htmlLanguageParticipants",

			Self::IconFonts => "iconFonts",

			Self::Icons => "icons",

			Self::IconThemes => "iconThemes",

			Self::InteractiveSession => "interactiveSession",

			Self::JSONValidation => "jsonValidation",

			Self::JSONValidationRegistry => "jsonValidationRegistry",

			Self::Keybindings => "keybindings",

			Self::LanguageModelChatProviders => "languageModelChatProviders",

			Self::LanguageModelTools => "languageModelTools",

			Self::LanguageModelToolSets => "languageModelToolSets",

			Self::Languages => "languages",

			Self::LinkPresentationProviders => "linkPresentationProviders",

			Self::MarkdownCodeBlockEditorProviders => "markdown.codeBlockEditorProviders",

			Self::MarkdownMarkdownItPlugins => "markdown.markdownItPlugins",

			Self::MarkdownPreviewScripts => "markdown.previewScripts",

			Self::MarkdownPreviewStyles => "markdown.previewStyles",

			Self::MCPServerDefinitionProviders => "mcpServerDefinitionProviders",

			Self::Menus => "menus",

			Self::NotebookRenderer => "notebookRenderer",

			Self::Notebooks => "notebooks",

			Self::ProblemMatchers => "problemMatchers",

			Self::ProblemPatterns => "problemPatterns",

			Self::ProductIconThemes => "productIconThemes",

			Self::ResourceLabelFormatters => "resourceLabelFormatters",

			Self::SemanticTokenModifiers => "semanticTokenModifiers",

			Self::SemanticTokenScopes => "semanticTokenScopes",

			Self::SemanticTokenTypes => "semanticTokenTypes",

			Self::Snippets => "snippets",

			Self::StatusBarItems => "statusBarItems",

			Self::Submenus => "submenus",

			Self::TaskDefinitions => "taskDefinitions",

			Self::Terminal => "terminal",

			Self::TerminalQuickFixes => "terminalQuickFixes",

			Self::Themes => "themes",

			Self::TypeScriptServerPlugins => "typescriptServerPlugins",

			Self::Views => "views",

			Self::ViewsContainers => "viewsContainers",

			Self::ViewsWelcome => "viewsWelcome",

			Self::Walkthroughs => "walkthroughs",
		}
	}

	/// Classify one `contributes` section key; `None` means the key is outside
	/// the closed set and fails the section gate.
	pub fn From_Key(Key: &str) -> Option<Self> {
		Self::All.iter().copied().find(|Each| Each.Key() == Key)
	}

	/// Whether a typed row family exists for this section.
	pub fn Route(self) -> ContributionSectionRoute {
		match self {
			Self::Commands
			| Self::Menus
			| Self::Keybindings
			| Self::Configuration
			| Self::ConfigurationDefaults
			| Self::Views
			| Self::ViewsContainers
			| Self::Languages
			| Self::Grammars
			| Self::Themes
			| Self::IconThemes
			| Self::ProductIconThemes => ContributionSectionRoute::Typed,

			_ => ContributionSectionRoute::Stock,
		}
	}
}

/// Whether `Name` is a top-level directory the scanner never treats as an
/// extension. The policy list is owned by the caller
/// (`Common::Probe::ExtensionScan::Deny::DenyList`).
pub fn IsDeniedDirectory(Name: &str, Deny: &[&str]) -> bool {

	Deny.iter().any(|Each| *Each == Name)
}

/// Whether `Name` is a test-harness-only extension directory. The policy list
/// is owned by the caller
/// (`Common::Probe::ExtensionScan::Deny::TestOnlyExtensions`).
pub fn IsTestOnlyExtension(Name: &str, TestOnly: &[&str]) -> bool {

	TestOnly.iter().any(|Each| *Each == Name)
}

/// Whether a built-in directory is shipped in the product inventory: not
/// denied, not hidden, not test-only and not excluded by the build.
pub fn IsShippedBuiltin(
	Directory: &str,

	Excluded: &[String],

	Deny: &[&str],

	TestOnly: &[&str],
) -> bool {

	IsIncludedBuiltin(Directory, Excluded, Deny, TestOnly, false)
}

/// Whether a built-in directory belongs to the scanned inventory under the
/// launch's test-extension policy: not denied, not hidden, not excluded by the
/// build, and test-only names are admitted only when `IncludeTestOnly` is set.
pub fn IsIncludedBuiltin(
	Directory: &str,

	Excluded: &[String],

	Deny: &[&str],

	TestOnly: &[&str],

	IncludeTestOnly: bool,
) -> bool {

	!Directory.starts_with('.')

		&& !IsDeniedDirectory(Directory, Deny)

		&& (IncludeTestOnly || !IsTestOnlyExtension(Directory, TestOnly))

		&& !Excluded.iter().any(|Each| Each == Directory)
}

/// One menu row from `contributes.menus`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MenuRow {

	pub Command: String,

	pub Group: String,

	pub Menu: String,

	pub When: String,
}

/// One keybinding row from `contributes.keybindings`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeybindingRow {

	pub Command: String,

	pub Key: String,

	pub Platform: String,

	pub When: String,
}

/// One configuration property row from `contributes.configuration`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ConfigurationRow {

	pub Key: String,

	pub Type: String,

	#[serde(skip_serializing_if = "Option::is_none")]
	pub Default: Option<Value>,

	#[serde(skip_serializing_if = "Option::is_none")]
	pub Description: Option<String>,

	#[serde(skip_serializing_if = "Option::is_none")]
	pub MarkdownDescription: Option<String>,

	#[serde(skip_serializing_if = "Option::is_none")]
	pub Scope: Option<String>,

	#[serde(skip_serializing_if = "Option::is_none")]
	pub Enum: Option<Value>,

	#[serde(skip_serializing_if = "Option::is_none")]
	pub Tags: Option<Value>,

	#[serde(skip_serializing_if = "Option::is_none")]
	pub Items: Option<Value>,
}

/// One language-scoped default row from `contributes.configurationDefaults`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ConfigurationDefaultRow {

	pub Key: String,

	pub Value: Value,
}

/// One view row from `contributes.views`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewRow {

	pub Container: String,

	pub ID: String,

	pub Name: String,

	pub When: String,
}

/// One view container row from `contributes.viewsContainers`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewContainerRow {

	pub ID: String,

	pub Location: String,

	pub Title: String,
}

/// One language row from `contributes.languages`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguageRow {

	pub Aliases: Vec<String>,

	pub Extensions: Vec<String>,

	pub FilenamePatterns: Vec<String>,

	pub Filenames: Vec<String>,

	pub ID: String,

	/// `contributes.languages[].mimetypes` in manifest order; an older
	/// normalized row without the field decodes empty.
	#[serde(default)]
	pub Mimetypes: Vec<String>,
}

/// One grammar row from `contributes.grammars`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GrammarRow {

	pub Language: String,

	pub Path: String,

	pub ScopeName: String,
}

/// One theme row from `contributes.themes` / `iconThemes` /
/// `productIconThemes`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeRow {

	pub ID: String,

	pub Kind: String,

	pub Label: String,

	pub Path: String,

	pub UITheme: String,
}

/// One contributes section count.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SectionRow {

	pub Count: usize,

	pub Name: String,
}

/// One typed `contributes` section entry: the classified section key, the group
/// key for object-grouped sections (`menus`, `views`, `viewsContainers`,
/// `terminal`, `configuration`, `configurationDefaults`), the array index or
/// group ordinal, the extracted entry identifier and the complete declared
/// value verbatim. Arrays contribute one row per element, object-grouped
/// sections one row per group key, and scalar sections one row, so the number
/// of rows of a section equals its `SectionRow::Count`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SectionEntryRow {

	pub Section: String,

	pub Group: String,

	pub Index: u32,

	pub ID: String,

	pub Value: Value,
}

/// One parsed and normalized extension manifest.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Manifest {

	pub ID: String,

	pub Publisher: String,

	pub Name: String,

	pub Version: String,

	pub DisplayName: Option<String>,

	pub Description: Option<String>,

	pub Main: Option<String>,

	pub Browser: Option<String>,

	pub Engines: Value,

	pub Contributes: Value,

	pub ActivationEvents: Vec<String>,

	pub ImplicitActivationEvents: Vec<String>,

	pub NormalizedActivationEvents: Vec<String>,

	pub ExtensionDependencies: Vec<String>,

	pub ExtensionDependenciesDeclared: bool,

	pub ExtensionPack: Vec<String>,

	pub ExtensionPackDeclared: bool,

	pub EnabledAPIProposals: Vec<String>,

	pub ModuleType: Option<String>,

	pub IsUnderDevelopment: Option<bool>,

	pub Categories: Option<Vec<String>>,

	pub Keywords: Option<Vec<String>>,

	pub Repository: Option<Value>,

	pub Bugs: Option<Value>,

	pub Homepage: Option<String>,

	pub License: Option<String>,

	pub Icon: Option<String>,

	pub AIKey: Option<String>,

	pub ExtensionKind: Option<Value>,

	pub Capabilities: Option<Value>,

	pub Preview: Option<bool>,

	pub API: Option<String>,

	pub Commands: Vec<String>,

	pub Menus: Vec<MenuRow>,

	pub Keybindings: Vec<KeybindingRow>,

	pub Configurations: Vec<ConfigurationRow>,

	pub ConfigurationDefaults: Vec<ConfigurationDefaultRow>,

	pub Views: Vec<ViewRow>,

	pub ViewContainers: Vec<ViewContainerRow>,

	pub Languages: Vec<LanguageRow>,

	pub Grammars: Vec<GrammarRow>,

	pub Themes: Vec<ThemeRow>,

	pub Sections: Vec<SectionRow>,

	pub SectionEntries: Vec<SectionEntryRow>,
}

fn Text(Value: &Value, Key: &str) -> Option<String> {

	Value
		.get(Key)
		.and_then(|Each| Each.as_str())
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
}

fn Strings(Value: &Value, Key: &str) -> Vec<String> {

	let mut Out: Vec<String> = Value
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

/// Optional string array preserving declaration order and presence: absent or
/// non-array fields yield `None`, an explicit array yields `Some`.
fn OptionalStrings(Value: &Value, Key: &str) -> Option<Vec<String>> {

	Value.get(Key).and_then(Value::as_array).map(|Items| {
		Items
			.iter()
			.filter_map(|Each| Each.as_str().map(str::to_string))
			.collect()
	})
}

/// Optional non-null value copied from the raw manifest.
fn OptionalValue(Value: &Value, Key: &str) -> Option<Value> {

	Value.get(Key).filter(|Each| !Each.is_null()).cloned()
}

/// Read a string array out of an already-decoded normalized value.
fn StringsOf(Value: Option<&Value>) -> Vec<String> {

	Value
		.and_then(Value::as_array)
		.map(|Items| {
			Items
				.iter()
				.filter_map(|Each| Each.as_str().map(str::to_string))
				.collect()
		})
		.unwrap_or_default()
}

fn Array<'a>(Value: &'a Value, Key: &str) -> &'a [Value] {

	Value
		.get(Key)
		.and_then(|Each| Each.as_array())
		.map(Vec::as_slice)
		.unwrap_or(&[])
}

/// Whether the manifest has a runnable entry (`main` or `browser`). Upstream
/// returns no activation events at all when both are absent.
fn Runnable(Manifest: &Value) -> bool {

	["main", "browser"].iter().any(|Key| {
		Manifest.get(*Key).map(|Each| !Each.is_null()).unwrap_or(false)
	})
}

/// `<Prefix><Field>` for every array entry of `Section` whose field is a
/// non-empty string.
fn Event_Strings(
	Contributes: &Value,

	Section: &str,

	Field: &str,

	Prefix: &str,
) -> Vec<String> {

	let mut Out: Vec<String> = Vec::new();

	for Entry in Array(Contributes, Section) {
		if let Some(Value) = Text(Entry, Field) {
			Out.push(format!("{Prefix}{Value}"));
		}
	}

	Out
}

/// Derive the implicit activation events from one manifest's `contributes`,
/// following upstream's registered generators and the `main`/`browser` gate.
pub fn Implicit_Activation_Events(Manifest: &Value) -> Vec<String> {

	let mut Out: Vec<String> = Vec::new();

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
	let Terms: Vec<&Value> = match Contributes_Value.get("terminal") {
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
	ID: &str,

	Manifest: &Value,

	Implicit: &[String],
) -> Vec<String> {

	let mut Out: Vec<String> = Vec::new();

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

/// Number of declared units in one contributes section value: array length,
/// object key count or 1; the same measure the `Sections` counts carry.
pub fn Section_Count(Value: &Value) -> usize {

	match Value {
		Value::Array(Items) => Items.len(),

		Value::Object(Entries) => Entries.len(),

		_ => 1,
	}
}

/// Extract the primary identifier of one contributes entry value.
fn Entry_ID(Entry: &Value) -> String {

	if let Some(Text) = Entry.as_str() {
		return Text.to_string();
	}

	for Key in [
		"id",

		"command",

		"viewType",

		"type",

		"name",

		"vendor",

		"language",

		"key",

		"title",

		"label",

		"path",

		"scopeName",
	] {
		if let Some(Text) = Text(Entry, Key) {
			return Text;
		}
	}

	String::new()
}

/// Project one contributes section value into typed section entry rows. Arrays
/// yield one row per element, object-grouped sections one row per group key and
/// scalar sections one row, so the row count always equals
/// `Section_Count(Value)`.
pub fn Section_Entries(
	Section: &str,

	Value: &Value,

	Out: &mut Vec<SectionEntryRow>,
) {

	match Value {
		Value::Array(Items) => {
			for (Index, Entry) in Items.iter().enumerate() {
				Out.push(SectionEntryRow {
					Section: Section.to_string(),

					Group: String::new(),

					Index: Index as u32,

					ID: Entry_ID(Entry),

					Value: Entry.clone(),
				});
			}
		},

		Value::Object(Entries) => {
			let mut Keys: Vec<&String> = Entries.keys().collect();

			Keys.sort();

			for (Index, Group) in Keys.iter().enumerate() {
				let Entry = &Entries[*Group];

				Out.push(SectionEntryRow {
					Section: Section.to_string(),

					Group: (*Group).clone(),

					Index: Index as u32,

					ID: Entry_ID(Entry),

					Value: Entry.clone(),
				});
			}
		},

		_ => {
			Out.push(SectionEntryRow {
				Section: Section.to_string(),

				Group: String::new(),

				Index: 0,

				ID: Entry_ID(Value),

				Value: Value.clone(),
			});
		},
	}
}

/// Validate one manifest's declared sections and typed section entries: every
/// contributes section key must belong to the closed classification, every
/// section entry needs its declared section row and the per-section entry count
/// must equal the declared count. Unknown sections fail instead of vanishing
/// from coverage.
pub fn Validate_Sections(
	ID: &str,

	Sections: &[SectionRow],

	Entries: &[SectionEntryRow],
) -> Result<(), String> {

	let mut Declared: BBTreeMap<&str, usize> = BBTreeMap::new();

	for Row in Sections {
		if ContributionSection::From_Key(&Row.Name).is_none() {
			return Err(format!(
				"extension {ID}: contributes section `{}` is not classified by Hosted::ExtensionManifest::ContributionSection",

				Row.Name
			));
		}

		if Declared.insert(Row.Name.as_str(), Row.Count).is_some() {
			return Err(format!(
				"extension {ID}: contributes section `{}` is declared twice",

				Row.Name
			));
		}
	}

	let mut Counted: BBTreeMap<&str, usize> = BBTreeMap::new();

	for Row in Entries {
		if ContributionSection::From_Key(&Row.Section).is_none() {
			return Err(format!(
				"extension {ID}: contributes section `{}` is not classified by Hosted::ExtensionManifest::ContributionSection",

				Row.Section
			));
		}

		if !Declared.contains_key(Row.Section.as_str()) {
			return Err(format!(
				"extension {ID}: contributes section entry `{}` has no declared section row",

				Row.Section
			));
		}

		*Counted.entry(Row.Section.as_str()).or_insert(0) += 1;
	}

	for (Name, Count) in &Declared {
		let Seen = Counted.get(Name).copied().unwrap_or(0);

		if Seen != *Count {
			return Err(format!(
				"extension {ID}: contributes section `{Name}` declares {Count} entries but {Seen} typed rows were derived"
			));
		}
	}

	Ok(())
}

/// Parse one extension's manifest value into the typed, normalized form.
pub fn Parse(Directory: &str, Source: &Value) -> Manifest {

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

/// Project the typed manifest into the exact `Land.VSCodeContributions/1`
/// manifest row Rest publishes.
pub fn ToFactRow(Manifest: &Manifest, Directory: &str) -> Value {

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
		"SectionEntries": &Manifest.SectionEntries,
		"Sections": &Manifest.Sections,
		"Themes": &Manifest.Themes,
		"Version": &Manifest.Version,
		"ViewContainers": &Manifest.ViewContainers,
		"Views": &Manifest.Views,
	})
}

/// Project the normalized activation and contribution rows onto the camelCase
/// wire boundary Mountain and Cocoon consume.
pub fn ContributionRows(Manifest: &Manifest) -> Value {

	json!({
		"activationEvents": &Manifest.NormalizedActivationEvents,
		"commands": &Manifest.Commands,
		"configurationDefaults": &Manifest.ConfigurationDefaults,
		"configurations": &Manifest.Configurations,
		"declaredActivationEvents": &Manifest.ActivationEvents,
		"grammars": &Manifest.Grammars,
		"implicitActivationEvents": &Manifest.ImplicitActivationEvents,
		"keybindings": &Manifest.Keybindings,
		"languages": &Manifest.Languages,
		"menus": &Manifest.Menus,
		"sectionEntries": &Manifest.SectionEntries,
		"sections": &Manifest.Sections,
		"themes": &Manifest.Themes,
		"viewContainers": &Manifest.ViewContainers,
		"views": &Manifest.Views,
	})
}

/// Project the typed manifest into the camelCase normalized extension row
/// tagged `Land.ExtensionManifest/1`: identity, entries, engines, contributes,
/// activation events, contribution rows and every manifest metadata field
/// Mountain's `ExtensionDescriptionStateDTO` and Cocoon's InitData carry.
/// Optional fields are omitted when absent so the row preserves the raw
/// manifest's absent-versus-empty distinction.
pub fn Normalized(Manifest: &Manifest) -> Value {

	let mut Out = Map::new();

	Out.insert(
		String::from("activationEvents"),

		json!(&Manifest.NormalizedActivationEvents),
	);

	if let Some(Value) = &Manifest.AIKey {
		Out.insert(String::from("aiKey"), json!(Value));
	}

	if let Some(Value) = &Manifest.API {
		Out.insert(String::from("api"), json!(Value));
	}

	if let Some(Value) = &Manifest.Browser {
		Out.insert(String::from("browser"), json!(Value));
	}

	if let Some(Value) = &Manifest.Bugs {
		Out.insert(String::from("bugs"), json!(Value));
	}

	if let Some(Value) = &Manifest.Capabilities {
		Out.insert(String::from("capabilities"), json!(Value));
	}

	if let Some(Value) = &Manifest.Categories {
		Out.insert(String::from("categories"), json!(Value));
	}

	Out.insert(String::from("contributes"), Manifest.Contributes.clone());

	Out.insert(String::from("contributionRows"), ContributionRows(Manifest));

	Out.insert(
		String::from("declaredActivationEvents"),

		json!(&Manifest.ActivationEvents),
	);

	if let Some(Value) = &Manifest.Description {
		Out.insert(String::from("description"), json!(Value));
	}

	if let Some(Value) = &Manifest.DisplayName {
		Out.insert(String::from("displayName"), json!(Value));
	}

	Out.insert(
		String::from("enabledApiProposals"),

		json!(&Manifest.EnabledAPIProposals),
	);

	Out.insert(String::from("engines"), Manifest.Engines.clone());

	if Manifest.ExtensionDependenciesDeclared {
		Out.insert(
			String::from("extensionDependencies"),

			json!(&Manifest.ExtensionDependencies),
		);
	}

	if let Some(Value) = &Manifest.ExtensionKind {
		Out.insert(String::from("extensionKind"), json!(Value));
	}

	if Manifest.ExtensionPackDeclared {
		Out.insert(
			String::from("extensionPack"),

			json!(&Manifest.ExtensionPack),
		);
	}

	if let Some(Value) = &Manifest.Homepage {
		Out.insert(String::from("homepage"), json!(Value));
	}

	if let Some(Value) = &Manifest.Icon {
		Out.insert(String::from("icon"), json!(Value));
	}

	Out.insert(
		String::from("identifier"),

		json!({ "_lower": Manifest.ID.to_lowercase(), "value": &Manifest.ID }),
	);

	Out.insert(
		String::from("implicitActivationEvents"),

		json!(&Manifest.ImplicitActivationEvents),
	);

	if let Some(Value) = &Manifest.IsUnderDevelopment {
		Out.insert(String::from("isUnderDevelopment"), json!(Value));
	}

	if let Some(Value) = &Manifest.Keywords {
		Out.insert(String::from("keywords"), json!(Value));
	}

	if let Some(Value) = &Manifest.License {
		Out.insert(String::from("license"), json!(Value));
	}

	if let Some(Value) = &Manifest.Main {
		Out.insert(String::from("main"), json!(Value));
	}

	Out.insert(String::from("name"), json!(&Manifest.Name));

	if let Some(Value) = &Manifest.Preview {
		Out.insert(String::from("preview"), json!(Value));
	}

	Out.insert(String::from("publisher"), json!(&Manifest.Publisher));

	if let Some(Value) = &Manifest.Repository {
		Out.insert(String::from("repository"), json!(Value));
	}

	Out.insert(String::from("schema"), json!(Schema));

	if let Some(Value) = &Manifest.ModuleType {
		Out.insert(String::from("type"), json!(Value));
	}

	Out.insert(String::from("version"), json!(&Manifest.Version));

	Value::Object(Out)
}

/// Consume one `Land.ExtensionManifest/1` normalized row back into the typed
/// manifest. Returns `None` for a foreign schema, a missing identity or a
/// malformed typed contribution row; callers then fall back to a legacy raw
/// manifest migration or skip the row.
pub fn ParseNormalized(Row: &Value) -> Option<Manifest> {

	if Row.get("schema").and_then(Value::as_str) != Some(Schema) {
		return None;
	}

	let Publisher = Row.get("publisher").and_then(Value::as_str)?.to_string();

	let Name = Row.get("name").and_then(Value::as_str)?.to_string();

	let Version = Row.get("version").and_then(Value::as_str)?.to_string();

	let ID = Row
		.pointer("/identifier/value")
		.and_then(Value::as_str)
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.unwrap_or_else(|| format!("{Publisher}.{Name}"));

	let Contributes =
		Row.get("contributes").cloned().unwrap_or_else(|| json!({}));

	let Rows =
		Row.get("contributionRows").cloned().unwrap_or_else(|| json!({}));

	let Typed = |Key: &str| -> Option<Value> {
		Some(Rows.get(Key).cloned().unwrap_or_else(|| json!([])))
	};

	let Declared = match Row.get("declaredActivationEvents") {
		Some(Each) => StringsOf(Some(Each)),

		None => {
			StringsOf(
				Row.get("activationEvents")
					.or_else(|| Rows.get("declaredActivationEvents")),
			)
		},
	};

	let Implicit = match Row.get("implicitActivationEvents") {
		Some(Each) => StringsOf(Some(Each)),

		None => StringsOf(Rows.get("implicitActivationEvents")),
	};

	let NormalizedEvents = match Row.get("activationEvents") {
		Some(Each) => StringsOf(Some(Each)),

		None => StringsOf(Rows.get("activationEvents")),
	};

	Some(Manifest {
		ID,
		Publisher,
		Name,
		Version,
		DisplayName: Row
			.get("displayName")
			.and_then(Value::as_str)
			.map(str::to_string),
		Description: Row
			.get("description")
			.and_then(Value::as_str)
			.map(str::to_string),
		Main: Row.get("main").and_then(Value::as_str).map(str::to_string),
		Browser: Row.get("browser").and_then(Value::as_str).map(str::to_string),
		Engines: Row
			.get("engines")
			.cloned()
			.unwrap_or_else(|| json!({ "vscode": "*" })),
		Contributes,
		ActivationEvents: Declared,
		ImplicitActivationEvents: Implicit,
		NormalizedActivationEvents: NormalizedEvents,
		ExtensionDependencies: StringsOf(Row.get("extensionDependencies")),
		ExtensionDependenciesDeclared: Row
			.get("extensionDependencies")
			.is_some(),
		ExtensionPack: StringsOf(Row.get("extensionPack")),
		ExtensionPackDeclared: Row.get("extensionPack").is_some(),
		EnabledAPIProposals: StringsOf(Row.get("enabledApiProposals")),
		ModuleType: Row.get("type").and_then(Value::as_str).map(str::to_string),
		IsUnderDevelopment: Row
			.get("isUnderDevelopment")
			.and_then(Value::as_bool),
		Categories: OptionalStrings(Row, "categories"),
		Keywords: OptionalStrings(Row, "keywords"),
		Repository: OptionalValue(Row, "repository"),
		Bugs: OptionalValue(Row, "bugs"),
		Homepage: Row
			.get("homepage")
			.and_then(Value::as_str)
			.map(str::to_string),
		License: Row.get("license").and_then(Value::as_str).map(str::to_string),
		Icon: Row.get("icon").and_then(Value::as_str).map(str::to_string),
		AIKey: Row.get("aiKey").and_then(Value::as_str).map(str::to_string),
		ExtensionKind: OptionalValue(Row, "extensionKind"),
		Capabilities: OptionalValue(Row, "capabilities"),
		Preview: Row.get("preview").and_then(Value::as_bool),
		API: Row.get("api").and_then(Value::as_str).map(str::to_string),
		Commands: StringsOf(Rows.get("commands")),
		Menus: serde_json::from_value(Typed("menus")?).ok()?,
		Keybindings: serde_json::from_value(Typed("keybindings")?).ok()?,
		Configurations: serde_json::from_value(Typed("configurations")?)
			.ok()?,
		ConfigurationDefaults: serde_json::from_value(Typed(
			"configurationDefaults",
		)?)
		.ok()?,
		Views: serde_json::from_value(Typed("views")?).ok()?,
		ViewContainers: serde_json::from_value(Typed("viewContainers")?)
			.ok()?,
		Languages: serde_json::from_value(Typed("languages")?).ok()?,
		Grammars: serde_json::from_value(Typed("grammars")?).ok()?,
		Themes: serde_json::from_value(Typed("themes")?).ok()?,
		Sections: serde_json::from_value(Typed("sections")?).ok()?,
		SectionEntries: serde_json::from_value(Typed("sectionEntries")?).ok()?,
	})
}

/// Flatten `package.nls.json` into `key -> message`, accepting a string or a
/// `{ "message": ... }` entry.
pub fn Messages(Source: &Value) -> Map<String, Value> {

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
pub fn ContainsPlaceholders(Value: &Value) -> bool {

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
pub fn Resolve(Value: &mut Value, NLS: &Map<String, Value>) {

	let mut Replaced = 0u32;

	let mut Unresolved = 0u32;

	ResolveCounted(Value, NLS, &mut Replaced, &mut Unresolved);
}

/// Replace `%key%` string values and count substitutions and unresolved keys.
pub fn ResolveCounted(
	Value: &mut Value,

	NLS: &Map<String, Value>,

	Replaced: &mut u32,

	Unresolved: &mut u32,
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
			"aiKey": "sample-ai-key",
			"api": "1",
			"bugs": {"url": "https://example.invalid/issues"},
			"capabilities": {"untrustedWorkspaces": {"supported": "limited"}},
			"categories": ["SCM Providers"],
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
							"default": true,
							"description": "Enable test",
							"type": "boolean"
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
			"extensionKind": ["workspace"],
			"extensionPack": [],
			"homepage": "https://example.invalid",
			"icon": "resources/icon.png",
			"keywords": ["sample"],
			"license": "MIT",
			"main": "./out/main.js",
			"name": "ext",
			"preview": true,
			"publisher": "test",
			"repository": {"url": "https://example.invalid/repository"},
			"type": "commonjs",
			"version": "1.2.3"
		})
	}

	#[test]
	fn Derive_Implicit_Events_From_Every_Generator_Section() {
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
	fn Give_Non_Runnable_Manifests_No_Activation_Events() {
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
	fn Parse_Identity_Contributions_And_Wire_Rows() {
		let Parsed = Parse("ext", &Sample());

		assert_eq!(Parsed.ID, "test.ext");

		assert_eq!(Parsed.Publisher, "test");

		assert_eq!(Parsed.Name, "ext");

		assert_eq!(Parsed.Version, "1.2.3");

		assert_eq!(Parsed.Main.as_deref(), Some("./out/main.js"));

		assert_eq!(Parsed.Commands, vec!["test.cmd".to_string()]);

		assert!(!Parsed.Menus.is_empty());

		assert_eq!(Parsed.Menus[0].Menu, "commandPalette");

		assert!(!Parsed.Keybindings.is_empty());

		assert!(!Parsed.Configurations.is_empty());

		assert_eq!(Parsed.Configurations[0].Key, "test.enabled");

		assert!(!Parsed.ConfigurationDefaults.is_empty());

		assert!(!Parsed.Views.is_empty());

		assert!(!Parsed.ViewContainers.is_empty());

		assert!(!Parsed.Languages.is_empty());

		assert_eq!(
			Parsed.EnabledAPIProposals,

			vec!["workspaceFolderLocations".to_string()]
		);

		assert!(!Parsed.Sections.is_empty());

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

		assert!(Wire.get("manifest").is_none());

		assert_eq!(Wire["categories"], json!(["SCM Providers"]));

		assert_eq!(Wire["aiKey"], "sample-ai-key");

		assert_eq!(Wire["extensionKind"], json!(["workspace"]));

		let Restored =
			ParseNormalized(&Wire).expect("normalized row round-trips");

		assert_eq!(Restored, Parsed);

		assert_eq!(Normalized(&Restored), Wire);
	}

	#[test]
	fn Omit_Absent_Optional_Fields_And_Reject_Foreign_Schemas() {
		let Parsed = Parse("acme.widget", &json!({}));

		let Wire = Normalized(&Parsed);

		assert_eq!(Wire["schema"], Schema);

		assert!(Wire.get("displayName").is_none());

		assert!(Wire.get("description").is_none());

		assert!(Wire.get("main").is_none());

		assert!(Wire.get("browser").is_none());

		assert!(Wire.get("extensionDependencies").is_none());

		assert!(Wire.get("extensionPack").is_none());

		assert!(Wire.get("manifest").is_none());

		let Restored =
			ParseNormalized(&Wire).expect("minimal normalized row round-trips");

		assert_eq!(Restored.DisplayName, None);

		assert_eq!(Restored.Main, None);

		assert_eq!(Restored.ExtensionDependenciesDeclared, false);

		assert_eq!(Restored.ExtensionPackDeclared, false);

		let mut Foreign = Wire.clone();

		Foreign["schema"] = json!("Other.Manifest/1");

		assert!(ParseNormalized(&Foreign).is_none());
	}

	#[test]
	fn Fall_Back_To_Directory_Identity_And_Resolve_NLS() {
		let Parsed = Parse("acme.widget", &json!({}));

		assert_eq!(Parsed.ID, "acme.widget");

		assert_eq!(Parsed.Publisher, "acme");

		assert_eq!(Parsed.Name, "widget");

		assert_eq!(Parsed.Version, "0.0.0");

		let NLS = Messages(&json!({
			"ignored": 42,
			"object": {"message": "Object Title"},
			"title": "Widget"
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
	fn Classify_Builtin_Inventory_Policy_Consistently() {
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

		assert!(!IsIncludedBuiltin(
			"vscode-test-resolver",

			&Excluded,

			&Deny,

			&TestOnly,

			false
		));

		assert!(IsIncludedBuiltin(
			"vscode-test-resolver",

			&Excluded,

			&Deny,

			&TestOnly,

			true
		));
	}

	#[test]
	fn Derive_And_Validate_Typed_Section_Entries_For_Every_Classified_Section() {
		let Parsed = Parse(
			"acme.sample",

			&json!({
				"contributes": {
					"authentication": [{"id": "auth.a"}],
					"commands": [{"command": "test.cmd"}],
					"menus": {"commandPalette": [{"command": "test.cmd", "when": "true"}]},
					"problemMatchers": [{"name": "matcher.one", "owner": "one"}],
					"snippets": [{"language": "rust", "path": "./snippets/rust.json"}],
					"terminal": {"profiles": [{"id": "profile.a"}]},
					"views": {"explorer": [{"id": "view.a", "name": "View A"}]}
				},
				"name": "sample",
				"publisher": "acme"
			})
		);

		for Row in &Parsed.Sections {
			let Class =
				ContributionSection::From_Key(&Row.Name).expect("classified section");

			let Rows = Parsed
				.SectionEntries
				.iter()
				.filter(|Each| Each.Section == Row.Name)
				.count();

			assert_eq!(Rows, Row.Count, "section {} row count", Row.Name);

			let _ = Class.Route();
		}

		assert!(Validate_Sections(&Parsed.ID, &Parsed.Sections, &Parsed.SectionEntries).is_ok());

		let Matcher = Parsed
			.SectionEntries
			.iter()
			.find(|Each| Each.Section == "problemMatchers")
			.expect("problem matcher entry");

		assert_eq!(Matcher.ID, "matcher.one");

		let Command = Parsed
			.SectionEntries
			.iter()
			.find(|Each| Each.Section == "commands")
			.expect("command entry");

		assert_eq!(Command.ID, "test.cmd");

		let Group = Parsed
			.SectionEntries
			.iter()
			.find(|Each| Each.Section == "menus")
			.expect("menu group entry");

		assert_eq!(Group.Group, "commandPalette");

		let Unknown = vec![SectionRow {
			Count: 1,

			Name: String::from("unknownSection"),
		}];

		assert!(Validate_Sections("acme.sample", &Unknown, &[]).is_err());

		let Missing = vec![SectionRow {
			Count: 2,

			Name: String::from("snippets"),
		}];

		assert!(Validate_Sections("acme.sample", &Missing, &Parsed.SectionEntries).is_err());
	}

	/// Contract law rows: absent optional wire fields obey the absence law and
	/// the closed status family round-trips.
	#[test]
	fn Emit_Held_Law_Rows_For_Absent_Optional_Wire_Fields() {
		let Parsed = Parse("acme.widget", &json!({}));

		let Wire = Normalized(&Parsed);

		let mut Rows = Carrier::Contract_Law_Rows();

		Rows.push(Carrier::Verify_Absence(
			Wire.get("displayName"),

			"absent optional displayName is omitted",
		));

		Rows.push(Carrier::Verify_Absence(
			Wire.get("main"),

			"absent optional main is omitted",
		));

		Rows.push(Carrier::Verify_Absence(
			Wire.get("manifest"),

			"the raw manifest is omitted from the wire row",
		));

		assert!(Carrier::Assert_Held_Laws(&Rows).Validate().is_ok());
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde::{Deserialize, Serialize};

use serde_json::{Map, Value, json};
