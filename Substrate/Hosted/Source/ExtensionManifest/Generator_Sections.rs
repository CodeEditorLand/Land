//! # Hosted::ExtensionManifest::Generator_Sections: contributes sections with an upstream activationEventsGenerator

/// The contributes sections whose upstream extension point registers an
/// `activationEventsGenerator` (`ImplicitActivationEvents.register`).
pub const Const: &[&str] = &[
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
