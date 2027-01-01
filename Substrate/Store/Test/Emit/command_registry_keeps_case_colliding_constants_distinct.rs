//! # LibraryStore::Test::Emit::command_registry_keeps_case_colliding_constants_distinct: command registry keeps case colliding constants distinct
//!
//! ## Contract
//!
//! - `Fn` pins the `command_registry_keeps_case_colliding_constants_distinct`
//!   case as authored.

#[test]
fn Fn() {

	let Rows = vec![
		Command_Row("GitHub.copilot-chat"),

		Command_Row("github.copilot-chat"),

		Command_Row("github.copilot.chat"),
	];

	let Text = Emit::Command_Registry::Fn(&Rows)
		.expect("command registry must render");

	assert!(
		Text.contains(
			"pub const GitHub_copilot_chat: &str = \"GitHub.copilot-chat\";"
		),

		"{Text}"
	);

	assert!(
		Text.contains(
			"pub const github_copilot_chat_2: &str = \"github.copilot-chat\";"
		),

		"{Text}"
	);

	assert!(
		Text.contains(
			"pub const github_copilot_chat_3: &str = \"github.copilot.chat\";"
		),

		"{Text}"
	);

	assert!(
		Text.contains(
			"const fn Build_All() -> [(&'static str, &'static str); 3] {"
		),

		"{Text}"
	);

	assert!(
		Text.contains(
			"pub const ALL: &[(&'static str, &'static str)] = &Build_All();"
		),

		"{Text}"
	);

	for ID in ["GitHub.copilot-chat", "github.copilot-chat", "github.copilot.chat"] {
		assert!(
			Text.contains(&format!("= \"{ID}\";")),

			"constant value {ID} is emitted: {Text}"
		);
	}

	assert!(
		!Text.contains("(&str"),

		"elided lifetime leaked into the command registry: {Text}"
	);

	let Names:Vec<String> = Text
		.lines()
		.filter_map(|Line| {
			let Rest = Line.trim().strip_prefix("pub const ")?;

			let Name = Rest.split(':').next()?;

			Name.contains("copilot").then(|| Name.to_lowercase())
		})
		.collect();

	let Unique:BBTreeSet<&String> = Names.iter().collect();

	assert_eq!(
		Names.len(),

		Unique.len(),

		"constants collide case-insensitively: {Names:?}"
	);
}

use bbtree::unsync::BBTreeSet;

use LibraryStore::{
	Build::Emit,
	Contract::{
		Capability::Type as Capability,
		Composition::Type as Composition,
	},
	Flow::Rail::Type as Rail,
	Projection::Subscription::Type as Subscription,
};

use crate::Support::Build::Emit::Command_Row::Fn as Command_Row;
