//! # Store::Context: the invocation context a reducer runs under
//!
//! ## What this is
//!
//! `Context::Type`: `{ Sender, Timestamp, Connection, Auth, Database, Seed }`
//! - who invoked a reducer, when, over which connection, under which auth
//! context, the store's own identity and the deterministic RNG seed.
//! `With(Context, Work)` makes one context current for the duration of `Work`
//! (restoring the previous one after); `Current()` returns it, or the
//! `Anonymous` context outside any `With` (host-invoked `init`, scheduled
//! reducers, checks). `Random()` draws the next value of the deterministic
//! generator (`SplitMix` over `Seed + Draw`), never external entropy;
//! `Random_At(Seed, Draw)` is the pure step. `For_Lifecycle(Which, Owner,
//! Connection)` gives the sender/connection rules: `Init`/`Upgrade` run as the
//! owner with no connection; `Connected`/`Disconnected` run as the owner with
//! the connection id; `Scheduled` runs as the store's own identity with no
//! connection.
//!
//! ## Why it exists
//!
//! Reducers only received the store path, so a reducer could not tell who
//! called it or when. The thread-local context gives reducers that information
//! without changing every reducer signature, and `Reducer::Run_In_Context` sets
//! it per call. A deterministic generator keeps a reducer reproducible: the
//! same seed and draw sequence give the same value on every replay.
//!
//! ## What it refuses
//!
//! - Nothing at this level: the context is descriptive. A consumer that
//!   requires a sender refuses an empty `Sender` itself (an anonymous call has
//!   no identity, never a fabricated one).

use std::cell::{Cell, RefCell};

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

	/// The store's own identity; empty when unnamed.
	pub Database:String,

	/// The deterministic RNG seed for this invocation.
	pub Seed:u64,
}

impl Type {
	/// The host-invoked context: no sender, no connection, no auth.
	pub fn Anonymous() -> Type {
		Type {
			Sender:String::new(),

			Timestamp:String::new(),

			Connection:String::new(),

			Auth:String::new(),

			Database:String::new(),

			Seed:0,
		}
	}
}

thread_local! {
	static Active:RefCell<Option<Type>> = const { RefCell::new(None) };

	static Draws:Cell<u64> = const { Cell::new(0) };
}

/// Run `Work` with `Context` as the current invocation context, restoring the
/// previous one afterwards; the deterministic generator's draw counter starts
/// at zero for the scope.
pub fn With<T>(
	Context:Type,

	Work:impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
	let Previous = Active.with(|Cell| Cell.borrow_mut().replace(Context));

	let Previous_Draws = Draws.with(|Cell| {
		let Draw = Cell.get();

		Cell.set(0);

		Draw
	});

	let Outcome = Work();

	Draws.with(|Cell| Cell.set(Previous_Draws));

	Active.with(|Cell| *Cell.borrow_mut() = Previous);

	Outcome
}

/// The current invocation context, or `Anonymous` outside any `With`.
pub fn Current() -> Type {
	Active.with(|Cell| Cell.borrow().clone()).unwrap_or_else(Type::Anonymous)
}

/// The store's own identity from the current context (empty when unnamed).
pub fn Database() -> String {
	Current().Database
}

/// The sender/connection rules per lifecycle phase: `Init`/`Upgrade` run as
/// the owner with no connection; `Connected`/`Disconnected` run as the owner
/// with the given connection id; `Scheduled` runs as the store's own identity
/// with no connection.
pub fn For_Lifecycle(
	Which:&str,

	Owner:&str,

	Connection:&str,
) -> Type {
	let mut Out = Type::Anonymous();

	Out.Database = Owner.to_string();

	match Which {
		"Init" | "Upgrade" => {
			Out.Sender = Owner.to_string();
		},

		"Connected" | "Disconnected" => {
			Out.Sender = Owner.to_string();

			Out.Connection = Connection.to_string();
		},

		"Scheduled" => {
			Out.Sender = Owner.to_string();
		},

		_ => {},
	}

	Out
}

/// The pure deterministic step: `SplitMix64` over `Seed` advanced by `Draw`.
pub fn Random_At(Seed:u64, Draw:u64) -> u64 {
	let mut X = Seed.wrapping_add(Draw.wrapping_mul(0x9E37_79B9_7F4A_7C15));

	X = (X ^ (X >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);

	X = (X ^ (X >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);

	X ^ (X >> 31)
}

/// The next deterministic value for the current context (never external
/// entropy): each call advances the draw counter for the `With` scope.
pub fn Random() -> u64 {
	let Seed = Current().Seed;

	let Draw = Draws.with(|Cell| {
		let Draw = Cell.get();

		Cell.set(Draw + 1);

		Draw
	});

	Random_At(Seed, Draw)
}
