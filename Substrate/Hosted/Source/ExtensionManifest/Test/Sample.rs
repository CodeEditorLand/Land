//! # Hosted::ExtensionManifest::Test::Sample: build the shared manifest fixture

/// Shared manifest fixture covering activation generators, contribution rows
/// and manifest metadata.
pub(super) fn Fn() -> Value {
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

use serde_json::{Value, json};
