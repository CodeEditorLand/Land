//! # Factory::Global: the shared lexicon, compiled once
//!
//! ## What this is
//!
//! The global lexicon table: `Definition.rs` holds the `L!` block and this
//! module compiles it once with `Lexicon::Compile` into a `OnceLock`.
//!
//! ## Why it exists
//!
//! Every expansion reads the same folded shapes; compiling the definition
//! block once per process keeps expansion cheap and deterministic.
//!
//! ## What it refuses
//!
//! Nothing at run time: a definition that does not compile panics with the
//! compiler's message (a build/test failure, not a call-site failure).

use std::sync::OnceLock;

use Lexicon::Table::Table;

static GLOBAL:OnceLock<Table> = OnceLock::new();

/// The compiled shared lexicon.
pub fn Fn() -> &'static Table {
	GLOBAL.get_or_init(|| {
		Lexicon::Compile::Fn(include_str!("../Definition.rs"))
			.expect("the shared lexicon definition compiles")
	})
}
