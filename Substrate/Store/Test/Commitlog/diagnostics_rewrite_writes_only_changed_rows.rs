//! # LibraryStore::Test::Commitlog::diagnostics_rewrite_writes_only_changed_rows: diagnostics replace only changed rows
//!
//! ## Contract
//!
//! - Writing the same diagnostics twice returns `0` on the second write (an
//!   unchanged rewrite writes zero rows) and leaves the rows unchanged.
//! - Changing one diagnostic writes one row; removing one inserts nothing and
//!   drops the stale row; the stored rows equal the incoming set after every
//!   write.

#[test]
fn Fn() {
	let At = Scratch("diagnostics-diff-write");

	let Diagnostic = |Subject: &str, Message: &str| {
		LibraryStore::Build::Check::Diagnostic::CheckDiagnostic {
			Check: "Sample_Check".to_string(),

			Digest: format!("digest-{Subject}-{Message}"),

			Message: Message.to_string(),

			Severity: "Error".to_string(),

			Subject: Subject.to_string(),
		}
	};

	let First = Diagnostic("alpha", "first");

	let Second = Diagnostic("beta", "second");

	let Write =
		|Rows: &[LibraryStore::Build::Check::Diagnostic::CheckDiagnostic]| {
			LibraryStore::Build::Check::Write_Diagnostics::Fn(&At, Rows)
				.expect("write diagnostics")
		};

	let Read = || {
		LibraryStore::Build::Check::Read_Diagnostics::Fn(&At)
			.expect("read diagnostics")
	};

	assert_eq!(Write(&[First.clone(), Second.clone()]), 2);

	assert_eq!(
		Write(&[First.clone(), Second.clone()]),
		0,
		"an unchanged rewrite writes zero rows"
	);

	assert_eq!(Read(), vec![First.clone(), Second.clone()]);

	let Mutated = Diagnostic("beta", "changed");

	assert_eq!(
		Write(&[First.clone(), Mutated.clone()]),
		1,
		"only the changed row is written"
	);

	assert_eq!(Read(), vec![First.clone(), Mutated.clone()]);

	assert_eq!(Write(&[Mutated.clone()]), 0, "removing a row inserts nothing");

	assert_eq!(Read(), vec![Mutated]);

	let _ = std::fs::remove_file(&At);
}

use crate::Support::Shared::Scratch::Fn as Scratch;
