//! # Hosted::Test::StageCache::Shared::SharedRootResolvesWorktreesAndOverride: shared cache root for worktrees and override
//!
//! ## Contract
//!
//! - `Fn`: a linked git worktree (`.git` pointer + `commondir`) resolves the
//!   same shared cache base as the main workspace, a plain checkout resolves
//!   its own workspace, and `LAND_SHARED_CACHE` overrides the base absolutely
//!   or relative to the shared workspace.

/// Linked worktrees, plain checkouts and `LAND_SHARED_CACHE` resolve the
/// shared cache base.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Base = crate::Harness::Temporary::Fn("shared-root");

	let Main = Base.join("Main");

	let Linked = Base.join("Linked");

	std::fs::create_dir_all(Main.join(".git").join("worktrees").join("wt"))
		.expect("main git directory");

	std::fs::create_dir_all(&Linked).expect("linked worktree directory");

	std::fs::write(Main.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.expect("main manifest");

	std::fs::write(Linked.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.expect("linked manifest");

	std::fs::write(Main.join(".git/worktrees/wt/commondir"), "../..\n")
		.expect("commondir");

	std::fs::write(
		Linked.join(".git"),
		format!("gitdir: {}\n", Main.join(".git/worktrees/wt").display()),
	)
	.expect("gitdir pointer");

	let Main = Hosted::File::Reads::Canonical::Fn(&Main);

	let Expected = Main.join("Target").join("build-reactor");

	assert_eq!(Hosted::Cache::Shared::Root(&Linked), Expected);

	assert_eq!(Hosted::Cache::Shared::Root(&Main), Expected);

	assert_eq!(
		Hosted::Stage::Cache::Manager_Of(&Main).Root(),
		Hosted::Stage::Cache::Manager_Of(&Linked).Root()
	);

	let Saved = std::env::var_os("LAND_SHARED_CACHE");

	let _Restore = crate::Harness::EnvironmentRestore::Struct {
		Name: "LAND_SHARED_CACHE",
		Saved,
	};

	let Override = Base.join("shared-override");

	// SAFETY: every test in this binary holds TestSupport::Serial::Fn and the
	// RAII guard restores the exact previous value before the next test can
	// run.
	unsafe {
		std::env::set_var("LAND_SHARED_CACHE", &Override);
	}

	assert_eq!(Hosted::Cache::Shared::Root(&Linked), Override);

	unsafe {
		std::env::set_var("LAND_SHARED_CACHE", "relative-cache");
	}

	assert_eq!(
		Hosted::Cache::Shared::Root(&Linked),
		Main.join("relative-cache")
	);

	drop(_Restore);

	let _ = std::fs::remove_dir_all(&Base);
}
