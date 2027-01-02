//! # Hosted::ExtensionManifest::ContributionSection::Key: the upstream manifest contributes key of one classified section

impl super::Enum {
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

			Self::MarkdownCodeBlockEditorProviders => {
				"markdown.codeBlockEditorProviders"
			},

			Self::MarkdownMarkdownItPlugins => "markdown.markdownItPlugins",

			Self::MarkdownPreviewScripts => "markdown.previewScripts",

			Self::MarkdownPreviewStyles => "markdown.previewStyles",

			Self::MCPServerDefinitionProviders => {
				"mcpServerDefinitionProviders"
			},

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
}
