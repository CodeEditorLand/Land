//! # CLI::Run::Lifecycle::Usage: the `Usage` verb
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
		"Store change <store> <path> <before> <after> <predicate> <gate> \
		 <verdict> <at>"
	);

	eprintln!(
		"Store land <store> <root> <path> <before> <predicate> <gate> \
		 <verdict> <at>"
	);

	eprintln!("Store normalise <store>");

	eprintln!("Store columns <store> [table]");

	eprintln!("Store listeners <store> [after]");

	eprintln!("Store refresh <store> <view>");

	eprintln!("Store migrate <store> <projection> <declared> <change>");

	eprintln!("Store compact <store>");

	eprintln!("Store collect <store>");

	eprintln!("Store repair <store>");

	eprintln!("Store audit <store>");

	eprintln!("Store machine <store>");

	eprintln!("Store plan <store> <id> <file> <revision> [derivation]");

	eprintln!("Store plans <store>");

	eprintln!("Store plan-show <store> <id>");

	eprintln!("Store hosts <store>");

	eprintln!("Store consumers <store> [context]");

	eprintln!("Store consumer <store> <service>");

	eprintln!("Store surface <store>");

	eprintln!("Store reach <store> [filter]");

	eprintln!("Store steps <store> [procedure]");

	eprintln!("Store schema <store> [filter]");

	eprintln!("Store boundary <store> [filter]");

	eprintln!("Store host <store> <id>");

	eprintln!("Store route <store>");

	eprintln!("Store routes <store>");

	eprintln!("Store project <store> <element> <dir>");

	eprintln!("Store rails <store>");

	eprintln!("Store select <store> <composition>");

	eprintln!("Store subscriptions <store>");

	eprintln!("Store touches <store>");

	eprintln!("Store manifests <store>");

	eprintln!("Store composition <store> <id> [output path]");

	eprintln!("Store eval <store> <key>");

	eprintln!("Store check <store>");

	eprintln!("Store keys <store> [family]");

	eprintln!("Store verify <store> <composition> <binary>");

	eprintln!("Store machines <store>");

	eprintln!("Store advance <store> <machine> <from> <event>");

	eprintln!("Store changes <store>");

	eprintln!("Store poll <store> <From>/<Kind>[/<Variant>] ...");

	eprintln!("Store publish <store> <Element> <Kind> <At> [Variant]");

	eprintln!("Store ask <store>");

	eprintln!("Store services <store>");

	eprintln!("Store channels <store>");

	std::process::exit(2);
}
