//! # Hosted::Platform::Process::Supervisor::Respawn: typed respawn closure and worker skip reason
//!
//! ## Contract
//!
//! - `Rebuild`: a `Send + Sync` closure returning the product launch future; it runs on the
//!   per-name respawn worker and returns `Ok(())` when the replacement child was installed.
//! - `Respawn_Skip`: why a due respawn was skipped: `Suppressed` (deliberate stop),
//!   `Running` (a child already owns the name) or `In_Progress` (another respawn owns it).
//!
//! ## Limits
//!
//! - Pure values only; the worker and `Begin_Restart`/`End_Restart` live in `Runtime::Respawn`.

/// Product closure that rebuilds and starts one replacement generation.
pub type Rebuild = std::sync::Arc<
	dyn Fn() -> std::pin::Pin<
		Box<dyn std::future::Future<Output = Result<(), String>> + Send>,
	> + Send
		+ Sync,
>;

/// Why a scheduled respawn was skipped before invoking `Rebuild`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Respawn_Skip {
	/// A deliberate shutdown/close suppressed automatic restarts.
	Suppressed,

	/// A child already owns the name (manual relaunch or live generation).
	Running,

	/// Another respawn worker already owns the in-progress guard.
	In_Progress,
}
