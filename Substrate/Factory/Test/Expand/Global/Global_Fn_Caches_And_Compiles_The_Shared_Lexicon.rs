//! # Factory::Test::Expand::Global::Global_Fn_Caches_And_Compiles_The_Shared_Lexicon: global cache
//!
//! ## Contract
//!
//! - `Global::Load::Fn` reuses the thread-local table, `Global::Compile::Fn`
//!   compiles deterministically, `Global::Clear::Fn` drops the cache and
//!   another thread caches its own table.

#[test]
fn Fn() {

	Factory::Global::Clear::Fn();

	let First = Factory::Global::Load::Fn().expect("global lexicon compiles");

	assert!(
		Rc::ptr_eq(
			&First,

			&Factory::Global::Load::Fn().expect("cached lexicon")
		),

		"second call must reuse the cached table"
	);

	let Expected = Shape_Rows(&First);

	assert!(!Expected.is_empty());

	assert!(Expected.iter().any(|(_, Name)| Name == "Texted"));

	assert!(Expected.iter().any(|(_, Name)| Name == "Or"));

	// Compile is uncached, deterministic and matches the cached table's rows.
	let Compiled =
		Factory::Global::Compile::Fn().expect("compile shared lexicon");

	assert_eq!(Shape_Rows(&Compiled), Expected);

	assert_eq!(
		Shape_Rows(&Factory::Global::Compile::Fn().expect("compile again")),

		Expected
	);

	// Clear drops the cache: the next Fn compiles a fresh table with the same
	// shape rows.
	Factory::Global::Clear::Fn();

	let Third = Factory::Global::Load::Fn().expect("recompiled lexicon");

	assert!(!Rc::ptr_eq(&First, &Third), "Clear must drop the cached table");

	assert_eq!(Shape_Rows(&Third), Expected);

	// The cache is thread-local: another thread compiles and caches its own.
	let Handle = std::thread::spawn(move || {
		Factory::Global::Clear::Fn();

		let A = Factory::Global::Load::Fn().expect("thread lexicon");

		assert!(Rc::ptr_eq(
			&A,

			&Factory::Global::Load::Fn().expect("thread cached lexicon")
		));

		Shape_Rows(&A) == Expected
	});

	assert!(Handle.join().expect("thread joined"));
}

use std::rc::Rc;

use crate::Support::ShapeRows::Fn as Shape_Rows;
