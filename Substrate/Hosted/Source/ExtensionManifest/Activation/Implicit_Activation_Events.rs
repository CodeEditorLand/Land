//! # Hosted::ExtensionManifest::Activation::Implicit_Activation_Events: derive implicit activation events from contributes

/// Derive the implicit activation events from one manifest's `contributes`,
/// following upstream's registered generators and the `main`/`browser` gate.
pub fn Fn(Manifest: &Value) -> Vec<String> {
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

use serde_json::Value;

use super::super::Raw::Array::Fn as Array;
use super::super::Raw::Event_Strings::Fn as Event_Strings;
use super::super::Raw::Runnable::Fn as Runnable;
use super::super::Raw::Text::Fn as Text;
