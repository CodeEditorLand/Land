//! # Hosted::SessionScope::Test: deterministic session-scope owner tests
//!
//! ## Contract
//!
//! - Exercises the set form (`SessionScope<Key>`) and map form
//!   (`SessionScope<Key, Value>`): insert/add/contains/get/remove/clear and
//!   ordered entries.
//! - Exercises generation fencing: a clear advances the generation and every
//!   `_At_Generation` operation carrying the old generation is refused without
//!   mutating; a fence captured after the clear succeeds.
//! - Exercises two consecutive restarts: after the second clear no handle,
//!   provider or terminal owner from either previous session remains, and
//!   reattachment can register fresh entries.
//! - Exercises concurrent access from several threads and a `static`
//!   declaration through the `const fn` constructor.

#[test]
fn set_form_adds_contains_removes_and_clears() {

	let Scope:SessionScope<String> = SessionScope::New();

	assert_eq!(Scope.Generation(), 0);

	assert!(Scope.Is_Empty());

	assert!(Scope.Add("publisher.one".to_string()));

	assert!(!Scope.Add("publisher.one".to_string()));

	assert!(Scope.Contains(&"publisher.one".to_string()));

	assert!(!Scope.Contains(&"publisher.two".to_string()));

	assert_eq!(Scope.Len(), 1);

	assert!(Scope.Remove(&"publisher.one".to_string()));

	assert!(!Scope.Remove(&"publisher.one".to_string()));

	assert!(Scope.Is_Empty());

	assert!(Scope.Add("publisher.one".to_string()));

	assert_eq!(Scope.Clear(), 1);

	assert_eq!(Scope.Generation(), 1);

	assert!(Scope.Is_Empty());
}

#[test]
fn map_form_inserts_gets_removes_and_orders_entries() {

	let Scope:SessionScope<String, u64> = SessionScope::New();

	assert_eq!(Scope.Insert("terminal.b".to_string(), 2), None);

	assert_eq!(Scope.Insert("terminal.a".to_string(), 1), None);

	assert_eq!(Scope.Insert("terminal.b".to_string(), 9), Some(2));

	assert_eq!(Scope.Get(&"terminal.a".to_string()), Some(1));

	assert_eq!(Scope.Get(&"terminal.b".to_string()), Some(9));

	assert_eq!(
		Scope.Entries(),

		vec![("terminal.a".to_string(), 1), ("terminal.b".to_string(), 9)]
	);

	assert_eq!(Scope.Remove(&"terminal.a".to_string()), Some(1));

	assert_eq!(Scope.Remove(&"terminal.a".to_string()), None);

	assert_eq!(Scope.Len(), 1);

	assert_eq!(Scope.Clear(), 1);

	assert!(Scope.Is_Empty());

	assert_eq!(Scope.Generation(), 1);
}

#[test]
fn clear_on_empty_scope_still_advances_generation() {

	let Scope:SessionScope<String> = SessionScope::New();

	assert_eq!(Scope.Clear(), 0);

	assert_eq!(Scope.Generation(), 1);

	assert_eq!(Scope.Clear(), 0);

	assert_eq!(Scope.Generation(), 2);
}

#[test]
fn stale_generation_is_refused_without_mutating() {

	let Scope:SessionScope<String, u64> = SessionScope::New();

	let First = Scope.Generation();

	assert_eq!(
		Scope.Insert_At_Generation(First, "old".to_string(), 1),

		Ok(None)
	);

	assert_eq!(Scope.Clear_At_Generation(First), Ok(1));

	let Second = Scope.Generation();

	assert_eq!(Second, First + 1);

	assert_eq!(
		Scope.Insert_At_Generation(First, "stale".to_string(), 2),

		Err(Stale_Generation { Supplied:First, Current:Second })
	);

	assert_eq!(
		Scope.Get_At_Generation(First, &"old".to_string()),

		Err(Stale_Generation { Supplied:First, Current:Second })
	);

	assert_eq!(
		Scope.Contains_At_Generation(First, &"stale".to_string()),

		Err(Stale_Generation { Supplied:First, Current:Second })
	);

	assert_eq!(
		Scope.Remove_At_Generation(First, &"stale".to_string()),

		Err(Stale_Generation { Supplied:First, Current:Second })
	);

	assert_eq!(
		Scope.Clear_At_Generation(First),

		Err(Stale_Generation { Supplied:First, Current:Second })
	);

	assert_eq!(
		Scope.Add_At_Generation(First, "stale".to_string()),

		Err(Stale_Generation { Supplied:First, Current:Second })
	);

	assert_eq!(Scope.Generation(), Second);

	assert!(Scope.Is_Empty());

	assert_eq!(
		Scope.Insert_At_Generation(Second, "fresh".to_string(), 3),

		Ok(None)
	);

	assert_eq!(
		Scope.Get_At_Generation(Second, &"fresh".to_string()),

		Ok(Some(3))
	);

	assert_eq!(
		Scope.Contains_At_Generation(Second, &"fresh".to_string()),

		Ok(true)
	);

	assert_eq!(
		Scope.Remove_At_Generation(Second, &"fresh".to_string()),

		Ok(Some(3))
	);

	assert_eq!(Scope.Clear_At_Generation(Second), Ok(0));

	assert_eq!(Scope.Generation(), Second + 1);
}

#[test]
fn two_restarts_leave_no_stale_handles_providers_or_terminals() {

	let Terminals:SessionScope<String, u64> = SessionScope::New();

	let Providers:SessionScope<u32> = SessionScope::New();

	let Watched:SessionScope<String> = SessionScope::New();

	// Session one attaches a terminal owner, a provider handle and a watch.
	let First = Terminals.Generation();

	assert_eq!(
		Terminals.Insert_At_Generation(First, "ext-terminal-1".to_string(), 10),

		Ok(None)
	);

	assert!(Providers.Add_At_Generation(First, 1).is_ok());

	assert!(
		Watched.Add_At_Generation(First, "publisher.one".to_string()).is_ok()
	);

	// First restart clears every session scope.
	assert_eq!(Terminals.Clear(), 1);

	assert_eq!(Providers.Clear(), 1);

	assert_eq!(Watched.Clear(), 1);

	assert!(!Terminals.Contains(&"ext-terminal-1".to_string()));

	assert!(!Providers.Contains(&1));

	assert!(!Watched.Contains(&"publisher.one".to_string()));

	// Session two attaches its own owner, provider and watch, then restarts.
	let Second = Terminals.Generation();

	assert_eq!(
		Terminals.Insert_At_Generation(
			Second,

			"ext-terminal-2".to_string(),

			20
		),

		Ok(None)
	);

	assert!(Providers.Add_At_Generation(Second, 2).is_ok());

	assert!(
		Watched.Add_At_Generation(Second, "publisher.two".to_string()).is_ok()
	);

	// Stale fences from either earlier session cannot write into session three.
	assert!(Terminals.Clear() >= 1);

	assert!(Providers.Clear() >= 1);

	assert!(Watched.Clear() >= 1);

	let Third = Terminals.Generation();

	assert!(
		Terminals
			.Insert_At_Generation(First, "ext-terminal-1".to_string(), 10)
			.is_err()
	);

	assert!(
		Terminals
			.Insert_At_Generation(Second, "ext-terminal-2".to_string(), 20)
			.is_err()
	);

	assert!(Providers.Add_At_Generation(First, 1).is_err());

	assert!(Providers.Add_At_Generation(Second, 2).is_err());

	assert!(
		Watched.Add_At_Generation(First, "publisher.one".to_string()).is_err()
	);

	assert!(
		Watched.Add_At_Generation(Second, "publisher.two".to_string()).is_err()
	);

	assert!(Terminals.Is_Empty());

	assert!(Providers.Is_Empty());

	assert!(Watched.Is_Empty());

	// Session three reattaches with fresh entries only.
	assert_eq!(
		Terminals.Insert_At_Generation(Third, "ext-terminal-3".to_string(), 30),

		Ok(None)
	);

	assert!(Providers.Add_At_Generation(Third, 3).is_ok());

	assert!(
		Watched.Add_At_Generation(Third, "publisher.three".to_string()).is_ok()
	);

	assert_eq!(Terminals.Len(), 1);

	assert_eq!(Providers.Entries(), vec![(3, ())]);

	assert_eq!(Watched.Len(), 1);

	assert!(!Terminals.Contains(&"ext-terminal-1".to_string()));

	assert!(!Terminals.Contains(&"ext-terminal-2".to_string()));

	assert!(!Providers.Contains(&1));

	assert!(!Providers.Contains(&2));

	assert!(!Watched.Contains(&"publisher.one".to_string()));

	assert!(!Watched.Contains(&"publisher.two".to_string()));
}

#[test]
fn concurrent_inserts_and_clears_stay_consistent() {

	let Scope:SessionScope<String> = SessionScope::New();

	let Handles:Vec<_> = (0..8)
		.map(|Index| {
			let Name = format!("publisher.extension{Index}");

			std::thread::spawn(move || {
				for _ in 0..32 {
					let _ = Scope.Add(Name.clone());

					let _ = Scope.Contains(&Name);

					let _ = Scope.Clear();
				}
			})
		})
		.collect();

	for Handle in Handles {
		Handle.join().expect("scope thread");
	}

	assert!(Scope.Clear() >= 1);

	assert!(Scope.Is_Empty());

	let _ = Scope.Generation();
}

static Process_Wide:SessionScope<String> = SessionScope::New();

#[test]
fn static_declaration_uses_const_constructor() {

	assert!(Process_Wide.Add("static.entry".to_string()));

	assert!(Process_Wide.Contains(&"static.entry".to_string()));

	assert!(Process_Wide.Remove(&"static.entry".to_string()));
}

use super::{SessionScope, Stale_Generation};
