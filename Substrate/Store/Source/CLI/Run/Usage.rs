//! # CLI::Run::Usage: the `Usage` verb
//!
//! ## Contract
//!
//! - `Fn() -> !`: the `Usage` verb handler; reads the argv-shaped `Arguments`
//!   built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn() -> ! {
	eprintln!(
		"store change <store> <path> <before> <after> <predicate> <gate> \
		 <verdict> <at>"
	);

	eprintln!(
		"store land <store> <root> <path> <before> <predicate> <gate> \
		 <verdict> <at>"
	);

	eprintln!("store normalise <store>");

	eprintln!("store columns <store> [table]");

	eprintln!("store listeners <store> [after]");

	eprintln!("store refresh <store> <view>");

	eprintln!("store migrate <store> <projection> <declared> <change>");

	eprintln!("store machine <store>");

	eprintln!("store plan <store> <id> <file> <revision> [derivation]");

	eprintln!("store plans <store>");

	eprintln!("store plan-show <store> <id>");

	eprintln!("store hosts <store>");

	eprintln!("store consumers <store> [context]");

	eprintln!("store consumer <store> <service>");

	eprintln!("store surface <store>");

	eprintln!("store reach <store> [filter]");

	eprintln!("store steps <store> [procedure]");

	eprintln!("store schema <store> [filter]");

	eprintln!("store boundary <store> [filter]");

	eprintln!("store host <store> <id>");

	eprintln!("store route <store>");

	eprintln!("store routes <store>");

	eprintln!("store project <store> <element> <dir>");

	eprintln!("store rails <store>");

	eprintln!("store select <store> <composition>");

	eprintln!("store subscriptions <store>");

	eprintln!("store touches <store>");

	eprintln!("store manifests <store>");

	eprintln!("store composition <store> <id> [output path]");

	eprintln!("store eval <store> <key>");

	eprintln!("store check <store>");

	eprintln!("store keys <store> [family]");

	eprintln!("store verify <store> <composition> <binary>");

	eprintln!("store machines <store>");

	eprintln!("store advance <store> <machine> <from> <event>");

	eprintln!("store changes <store>");

	eprintln!("store poll <store> <From>/<Kind>[/<Variant>] ...");

	eprintln!("store publish <store> <Element> <Kind> <At> [Variant]");

	eprintln!("store ask <store>");

	eprintln!("store services <store>");

	eprintln!("store channels <store>");

	std::process::exit(2);
}
