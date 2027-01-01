//! # Eliminate::Transform::Analyze::Splice::Support::Effect::MacroAllowed: expression macros

/// Macros whose token stream is ordinary expressions, so an impure initialiser
/// may be spliced there when it evaluates first.
pub(in super::super::super) fn Fn(Name:&str) -> bool {

	matches!(
		Name,

		"json"
			| "format"
			| "vec"
			| "matches"
			| "print"
			| "println"
			| "eprint"
			| "eprintln"
			| "write"
			| "writeln"
			| "panic"
			| "assert"
			| "assert_eq"
			| "assert_ne"
			| "format_args"
			| "dev_log"
			| "log"
			| "debug"
			| "info"
			| "warn"
			| "error"
			| "trace"
	)
}
