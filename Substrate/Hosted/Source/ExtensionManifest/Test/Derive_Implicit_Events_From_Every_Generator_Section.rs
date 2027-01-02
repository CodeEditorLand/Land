//! # Hosted::ExtensionManifest::Test::Derive_Implicit_Events_From_Every_Generator_Section: implicit events for every generator section

#[test]
fn Fn() {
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

use crate::ExtensionManifest::Activation::Implicit_Activation_Events::Fn as Implicit_Activation_Events;
use crate::ExtensionManifest::Activation::Normalized_Activation_Events::Fn as Normalized_Activation_Events;

use super::Sample::Fn as Sample;
