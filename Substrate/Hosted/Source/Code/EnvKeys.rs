//! # Hosted::Code::EnvKeys: literal env keys read by a source text
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Prefixes>, <Into>)`: inserts the literal keys read via
//!   `option_env!`, `env!`, `env::var`, `process.env[...]` and `process.env.X`
//!   in the named namespaces.
//! - `MUST` filter every candidate key through `EnvKey::Fn` (mechanism:
//!   `EnvKey::Fn`).
//!
//! ## Limits
//!
//! - Textual (marker scan), not AST-based; computed keys and aliases are not
//!   seen.
//! - `process.env.X` keys stop at the first non-alphanumeric/underscore
//!   character.

use bbtree::unsync::BBTreeSet;

/// Collect the literal env keys one text reads in the named namespaces:
/// `option_env!("X")`, `env!("X")`, `env::var("X")`, `process.env["X"]` and
/// `process.env.X`.
pub fn Fn(Text:&str, Prefixes:&[&str], Into:&mut BBTreeSet<String>) {

	for Marker in ["option_env!(\"", "env!(\"", "env::var(\"", "process.env[\""]
	{
		let mut Rest = Text;

		while let Some(At) = Rest.find(Marker) {
			Rest = &Rest[At + Marker.len()..];

			if let Some(End) = Rest.find('"') {
				let Key = &Rest[..End];

				if super::EnvKey::Fn(Key, Prefixes) {
					Into.insert(Key.to_string());
				}
			}
		}
	}

	let Marker = "process.env.";

	let mut Rest = Text;

	while let Some(At) = Rest.find(Marker) {
		Rest = &Rest[At + Marker.len()..];

		let Key:String = Rest
			.chars()
			.take_while(|Each| Each.is_ascii_alphanumeric() || *Each == '_')
			.collect();

		if super::EnvKey::Fn(&Key, Prefixes) {
			Into.insert(Key);
		}
	}
}
