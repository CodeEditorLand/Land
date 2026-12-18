//! # Store::Context: the invocation context a reducer runs under
//!
//! ## What this is
//!
//! `Context::Type`: `{ Sender, Timestamp, Connection, Auth }` - who invoked a
//! reducer, when, over which connection, under which auth context.
//! `With(Context, Work)` makes one context current for the duration of `Work`
//! (restoring the previous one after); `Current()` returns it, or the
//! `Anonymous` context outside any `With` (host-invoked `init`, scheduled
//! reducers, checks).
//!
//! ## Why it exists
//!
//! Reducers only received the store path, so a reducer could not tell who
//! called it or when. The thread-local context gives reducers that information
//! without changing every reducer signature, and `Reducer::Run_In_Context` sets
//! it per call.
//!
//! ## What it refuses
//!
//! - Nothing at this level: the context is descriptive. A consumer that
//!   requires a sender refuses an empty `Sender` itself (an anonymous call has
//!   no identity, never a fabricated one).

use std::cell::RefCell;

/// Who invoked a reducer, when, over which connection, under which auth.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Type {
	/// The caller identity (`Identity`); empty for host-invoked calls.
	pub Sender:String,

	/// The invocation time (ISO-8601); empty when unknown.
	pub Timestamp:String,

	/// The client connection id; empty for init/scheduled/host calls.
	pub Connection:String,

	/// The auth context description; empty when none.
	pub Auth:String,
}

impl Type {
	/// The host-invoked context: no sender, no connection, no auth.
	pub fn Anonymous() -> Type {
		Type {
			Sender:String::new(),

			Timestamp:String::new(),

			Connection:String::new(),

			Auth:String::new(),
		}
	}
}

thread_local! {
	static Active:RefCell<Option<Type>> = const { RefCell::new(None) };
}

/// Run `Work` with `Context` as the current invocation context, restoring the
/// previous one afterwards.
pub fn With<T>(
	Context:Type,

	Work:impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
	let Previous = Active.with(|Cell| Cell.borrow_mut().replace(Context));

	let Outcome = Work();

	Active.with(|Cell| *Cell.borrow_mut() = Previous);

	Outcome
}

/// The current invocation context, or `Anonymous` outside any `With`.
pub fn Current() -> Type {
	Active.with(|Cell| Cell.borrow().clone()).unwrap_or_else(Type::Anonymous)
}
