//! # Hosted::ExtensionManifest::ContributionSection: the closed classification of upstream contributes section keys
//!
//! ## Contract
//!
//! - `Enum` is keyed by the manifest `contributes` key itself: the key is an
//!   external upstream contract, and the set differs from the registered
//!   extension point ids (`Store::Interface::ExtensionPoint`), so
//!   classification uses the contributes key. An unclassified section fails the
//!   contribution fact gate instead of disappearing from coverage.
//! - The enum, its sorted `All` list and its `Key`, `From_Key` and `Route`
//!   projections are declared once by `Contribution_Section!`; a row carries the
//!   variant, its exact upstream key and its delivery route.
//! - `Enum::All` lists every classified section in ascending key order;
//!   `Enum::Key` returns the upstream contributes key; `Enum::From_Key`
//!   classifies one key (`None` outside the closed set); `Enum::Route` names
//!   typed-row sections versus raw stock pass-through sections.
//!
//! ## Limits
//!
//! - The closed set mirrors the pinned upstream extension manifests; a new
//!   upstream contributes key must be added here or the fact gate fails.
//! - The row order is the `All` order: a new row is inserted at its sorted
//!   position by the lower-cased key; `ContributionSection/Tests.rs` pins the
//!   order, label uniqueness and unknown-key refusal.
//!
//! Schema index: `ContributionSection` declares the one contributes-section
//! table and its module-local `Tests` negative controls.

/// Declares the one authored contributes-section table: the closed `Enum`,
/// its key labels, its delivery routes and its sorted `All`/`Key`/`From_Key`/
/// `Route` projections.
macro_rules! Contribution_Section {
	($(
		$Variant:ident => {
			Key: $Key:literal,
			Route: $Route:expr $(,)?
		}
	),+ $(,)?
	) => {
		/// The closed set of `contributes` section keys the pinned upstream extension
		/// manifests declare. Keyed by the manifest `contributes` key itself: the key
		/// is an external upstream contract, and the set differs from the registered
		/// extension point ids (`Store::Interface::ExtensionPoint`), so classification
		/// uses the contributes key. An unclassified section fails the contribution
		/// fact gate instead of disappearing from coverage.
		#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
		pub enum Enum {
			$($Variant,)+
		}

		impl Enum {
			/// Every classified contributes section key, sorted by key.
			pub const All: &'static [Self] = &[$(Enum::$Variant),+];

			/// The upstream manifest `contributes` key this variant classifies.
			pub fn Key(self) -> &'static str {
				match self {
					$(Enum::$Variant => $Key,)+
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
					$(Enum::$Variant => $Route,)+
				}
			}
		}
	};
}

Contribution_Section! {
	Authentication => {
		Key: "authentication",
		Route: ContributionSectionRoute::Stock,
	},

	Breakpoints => {
		Key: "breakpoints",
		Route: ContributionSectionRoute::Stock,
	},

	ChatAgents => {
		Key: "chatAgents",
		Route: ContributionSectionRoute::Stock,
	},

	ChatOutputRenderers => {
		Key: "chatOutputRenderers",
		Route: ContributionSectionRoute::Stock,
	},

	ChatParticipants => {
		Key: "chatParticipants",
		Route: ContributionSectionRoute::Stock,
	},

	ChatPromptFiles => {
		Key: "chatPromptFiles",
		Route: ContributionSectionRoute::Stock,
	},

	ChatSessions => {
		Key: "chatSessions",
		Route: ContributionSectionRoute::Stock,
	},

	ChatSkills => {
		Key: "chatSkills",
		Route: ContributionSectionRoute::Stock,
	},

	ChatViewsWelcome => {
		Key: "chatViewsWelcome",
		Route: ContributionSectionRoute::Stock,
	},

	Colors => {
		Key: "colors",
		Route: ContributionSectionRoute::Stock,
	},

	Commands => {
		Key: "commands",
		Route: ContributionSectionRoute::Typed,
	},

	Configuration => {
		Key: "configuration",
		Route: ContributionSectionRoute::Typed,
	},

	ConfigurationDefaults => {
		Key: "configurationDefaults",
		Route: ContributionSectionRoute::Typed,
	},

	ContinueEditSession => {
		Key: "continueEditSession",
		Route: ContributionSectionRoute::Stock,
	},

	CustomEditors => {
		Key: "customEditors",
		Route: ContributionSectionRoute::Stock,
	},

	Debuggers => {
		Key: "debuggers",
		Route: ContributionSectionRoute::Stock,
	},

	Grammars => {
		Key: "grammars",
		Route: ContributionSectionRoute::Typed,
	},

	HTMLLanguageParticipants => {
		Key: "htmlLanguageParticipants",
		Route: ContributionSectionRoute::Stock,
	},

	IconFonts => {
		Key: "iconFonts",
		Route: ContributionSectionRoute::Stock,
	},

	Icons => {
		Key: "icons",
		Route: ContributionSectionRoute::Stock,
	},

	IconThemes => {
		Key: "iconThemes",
		Route: ContributionSectionRoute::Typed,
	},

	InteractiveSession => {
		Key: "interactiveSession",
		Route: ContributionSectionRoute::Stock,
	},

	JSONValidation => {
		Key: "jsonValidation",
		Route: ContributionSectionRoute::Stock,
	},

	JSONValidationRegistry => {
		Key: "jsonValidationRegistry",
		Route: ContributionSectionRoute::Stock,
	},

	Keybindings => {
		Key: "keybindings",
		Route: ContributionSectionRoute::Typed,
	},

	LanguageModelChatProviders => {
		Key: "languageModelChatProviders",
		Route: ContributionSectionRoute::Stock,
	},

	LanguageModelTools => {
		Key: "languageModelTools",
		Route: ContributionSectionRoute::Stock,
	},

	LanguageModelToolSets => {
		Key: "languageModelToolSets",
		Route: ContributionSectionRoute::Stock,
	},

	Languages => {
		Key: "languages",
		Route: ContributionSectionRoute::Typed,
	},

	LinkPresentationProviders => {
		Key: "linkPresentationProviders",
		Route: ContributionSectionRoute::Stock,
	},

	MarkdownCodeBlockEditorProviders => {
		Key: "markdown.codeBlockEditorProviders",
		Route: ContributionSectionRoute::Stock,
	},

	MarkdownMarkdownItPlugins => {
		Key: "markdown.markdownItPlugins",
		Route: ContributionSectionRoute::Stock,
	},

	MarkdownPreviewScripts => {
		Key: "markdown.previewScripts",
		Route: ContributionSectionRoute::Stock,
	},

	MarkdownPreviewStyles => {
		Key: "markdown.previewStyles",
		Route: ContributionSectionRoute::Stock,
	},

	MCPServerDefinitionProviders => {
		Key: "mcpServerDefinitionProviders",
		Route: ContributionSectionRoute::Stock,
	},

	Menus => {
		Key: "menus",
		Route: ContributionSectionRoute::Typed,
	},

	NotebookRenderer => {
		Key: "notebookRenderer",
		Route: ContributionSectionRoute::Stock,
	},

	Notebooks => {
		Key: "notebooks",
		Route: ContributionSectionRoute::Stock,
	},

	ProblemMatchers => {
		Key: "problemMatchers",
		Route: ContributionSectionRoute::Stock,
	},

	ProblemPatterns => {
		Key: "problemPatterns",
		Route: ContributionSectionRoute::Stock,
	},

	ProductIconThemes => {
		Key: "productIconThemes",
		Route: ContributionSectionRoute::Typed,
	},

	ResourceLabelFormatters => {
		Key: "resourceLabelFormatters",
		Route: ContributionSectionRoute::Stock,
	},

	SemanticTokenModifiers => {
		Key: "semanticTokenModifiers",
		Route: ContributionSectionRoute::Stock,
	},

	SemanticTokenScopes => {
		Key: "semanticTokenScopes",
		Route: ContributionSectionRoute::Stock,
	},

	SemanticTokenTypes => {
		Key: "semanticTokenTypes",
		Route: ContributionSectionRoute::Stock,
	},

	Snippets => {
		Key: "snippets",
		Route: ContributionSectionRoute::Stock,
	},

	StatusBarItems => {
		Key: "statusBarItems",
		Route: ContributionSectionRoute::Stock,
	},

	Submenus => {
		Key: "submenus",
		Route: ContributionSectionRoute::Stock,
	},

	TaskDefinitions => {
		Key: "taskDefinitions",
		Route: ContributionSectionRoute::Stock,
	},

	Terminal => {
		Key: "terminal",
		Route: ContributionSectionRoute::Stock,
	},

	TerminalQuickFixes => {
		Key: "terminalQuickFixes",
		Route: ContributionSectionRoute::Stock,
	},

	Themes => {
		Key: "themes",
		Route: ContributionSectionRoute::Typed,
	},

	TypeScriptServerPlugins => {
		Key: "typescriptServerPlugins",
		Route: ContributionSectionRoute::Stock,
	},

	Views => {
		Key: "views",
		Route: ContributionSectionRoute::Typed,
	},

	ViewsContainers => {
		Key: "viewsContainers",
		Route: ContributionSectionRoute::Typed,
	},

	ViewsWelcome => {
		Key: "viewsWelcome",
		Route: ContributionSectionRoute::Stock,
	},

	Walkthroughs => {
		Key: "walkthroughs",
		Route: ContributionSectionRoute::Stock,
	},
}

#[cfg(test)]
mod Tests;

use super::ContributionSectionRoute::Enum as ContributionSectionRoute;
