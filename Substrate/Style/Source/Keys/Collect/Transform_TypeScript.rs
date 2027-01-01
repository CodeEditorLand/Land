//! # Style::Keys::Collect::Transform_TypeScript: sort one script source
//!
//! ## Contract
//!
//! - `Fn(Source:&str, Path:&Path) -> String` MUST return the sorted text, or
//!   the source unchanged when it does not parse.
//!
//! ## Limits
//!
//! - Replaces only the entry spans through `Sort::Fn`.

/// Sort the keys of one script source.
pub fn Fn(Source: &str, Path: &Path) -> String {
	let Language = match super::Language::Fn(Path) {
		Some(Each) => Each,

		None => return Source.to_string(),
	};

	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::Fn::Fn(&Allocator, Source, Language);

	match Parsed.diagnostics.is_empty() {
		true => {},

		false => return Source.to_string(),
	}

	let mut Collector = super::Script_Collector::CollectScript_Collector {
		Source,

		Containers: Vec::new(),
	};

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Collector);

	let Comments: Vec<(usize, usize)> = Parsed
		.program
		.comments
		.iter()
		.map(|Each| (Each.span.start as usize, Each.span.end as usize))
		.collect();

	super::super::Sort::Fn(Source, &Comments, Collector.Containers)
}

use std::path::Path;
