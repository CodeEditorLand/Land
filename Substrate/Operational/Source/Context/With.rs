//! # Operational::Context::With: run work under one context
//!
//! ## Contract
//!
//! - `Fn<T>(Context, Work) -> Result<T, String>` MUST run `Work` with `Context`
//!   as the current invocation context, restoring the previous one afterwards;
//!   the deterministic generator's draw counter starts at zero for the scope.
//!
//! ## Limits
//!
//! - Thread-local only; the restore guard runs on return or unwind.

/// Run `Work` with `Context` as the current invocation context, restoring the
/// previous one afterwards; the deterministic generator's draw counter starts
/// at zero for the scope.
pub fn Fn<T>(
	Context: super::Type::OperationalContextRow,

	Work: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
	let Previous = super::Support::Local::Active
		.with(|Cell| Cell.borrow_mut().replace(Context));

	let _Restore = super::Support::Restore::ContextRestore {
		Draws: super::Support::Local::Draws.with(|Cell| {
			let Draw = Cell.get();

			Cell.set(0);

			Draw
		}),

		Previous,
	};

	Work()
}
