//! # Hosted::ExtensionManifest::ContributionSection: the closed classification of upstream contributes section keys
//!
//! ## Contract
//!
//! - `Enum` is keyed by the manifest `contributes` key itself: the key is an
//!   external upstream contract, and the set differs from the registered
//!   extension point ids (`Store::Interface::ExtensionPoint`), so
//!   classification uses the contributes key. An unclassified section fails the
//!   contribution fact gate instead of disappearing from coverage.
//! - `Enum::All` lists every classified section in ascending key order;
//!   `Enum::Key` returns the upstream contributes key; `Enum::From_Key`
//!   classifies one key (`None` outside the closed set); `Enum::Route` names
//!   typed-row sections versus raw stock pass-through sections.
//!
//! ## Limits
//!
//! - The closed set mirrors the pinned upstream extension manifests; a new
//!   upstream contributes key must be added here or the fact gate fails.

/// The closed set of `contributes` section keys the pinned upstream extension
/// manifests declare. Keyed by the manifest `contributes` key itself: the key
/// is an external upstream contract, and the set differs from the registered
/// extension point ids (`Store::Interface::ExtensionPoint`), so classification
/// uses the contributes key. An unclassified section fails the contribution
/// fact gate instead of disappearing from coverage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Enum {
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

pub mod All;

pub mod From_Key;

pub mod Key;

pub mod Route;
