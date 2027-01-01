//! # Hosted::Execution::Runtime: the one Tokio runtime builder and shared runtime
//!
//! ## Contract
//!
//! - `Configure(Builder, Topology)` applies the clamped worker count,
//!   blocking-pool cap and thread name to a multi-thread builder;
//!   `Build(Topology)` builds one runtime from the configured builder with
//!   every driver enabled.
//! - `Shared()` lazily builds one process-wide multi-thread runtime from
//!   `Topology::Shared()` and returns the same reference afterwards; `Handle()`
//!   clones its handle and `Block_On(Future)` drives a future on it.
//! - `Block_On_Owned(Runtime, Future)` drives a future on a caller-owned
//!   runtime; it is the one entry point owners use instead of calling
//!   `Runtime::block_on` directly.
//! - `Current_Thread()` builds a current-thread runtime with every driver
//!   enabled for an owner that needs a private synchronous executor.
//! - `Current()` returns the current Tokio handle when one exists;
//!   `Available()` is `Current().is_some()`.
//! - `Tauri_Handle_Of(Runtime)` returns the handle of an owned runtime for
//!   `tauri::async_runtime::set` and records it once as the process Tauri
//!   handle; `Tauri_Handle()` returns that recorded handle, or the shared
//!   runtime handle before registration. `Spawn::Tauri`/`Spawn::Tauri_Blocking`
//!   schedule on `Tauri_Handle()` without requiring a current runtime context.
//! - `MUST` not build a second process-wide runtime; every shared runtime
//!   consumer uses `Shared()`.
//!
//! ## Limits
//!
//! - `Shared()` lives for the process lifetime and is never shut down.
//! - `Block_On` panics when called from inside another Tokio runtime, as
//!   `Runtime::block_on` does.
//! - `Build` does not register the handle with Tauri; Mountain performs the
//!   `set` call with `Tauri_Handle_Of`.
//! - `Hosted` cannot depend on Tauri; only the handle contract lives here.
//! - `Tauri_Handle_Of` records the first handle only; the registering runtime
//!   must outlive every `Tauri_Handle`/`Spawn::Tauri` caller (Mountain keeps
//!   its runtime for the process lifetime).

/// Applies `Shape` to a multi-thread Tokio builder.
pub fn Configure(
	mut Builder: tokio::runtime::Builder,

	Shape: super::Topology::Tokio,
) -> tokio::runtime::Builder {
	let Shape = Shape.Clamped();

	Builder
		.worker_threads(Shape.WorkerThreads)
		.max_blocking_threads(Shape.MaxBlockingThreads)
		.thread_name(Shape.ThreadName);

	Builder
}

/// Builds one multi-thread Tokio runtime from `Shape`.
pub fn Build(
	Shape: super::Topology::Tokio,
) -> std::io::Result<tokio::runtime::Runtime> {
	Configure(tokio::runtime::Builder::new_multi_thread(), Shape)
		.enable_all()
		.build()
}

/// Builds a current-thread Tokio runtime with every driver enabled.
pub fn Current_Thread() -> std::io::Result<tokio::runtime::Runtime> {
	tokio::runtime::Builder::new_current_thread().enable_all().build()
}

/// The one process-wide shared multi-thread runtime.
pub fn Shared() -> &'static tokio::runtime::Runtime {
	static SHARED: OnceLock<tokio::runtime::Runtime> = OnceLock::new();

	SHARED.get_or_init(|| {
		Build(super::Topology::Tokio::Shared())
			.expect("Hosted::Execution shared runtime builds")
	})
}

/// A clone of the shared runtime's handle.
pub fn Handle() -> tokio::runtime::Handle { Shared().handle().clone() }

/// The handle registered with Tauri's async runtime, or the shared handle
/// before `Tauri_Handle_Of` was called.
pub fn Tauri_Handle() -> tokio::runtime::Handle {
	TAURI_HANDLE.get().cloned().unwrap_or_else(Handle)
}

/// The handle of an owned runtime, for `tauri::async_runtime::set`.
///
/// Records the handle once so `Tauri_Handle` and `Spawn::Tauri` schedule on the
/// same runtime Tauri uses.
pub fn Tauri_Handle_Of(
	Runtime: &tokio::runtime::Runtime,
) -> tokio::runtime::Handle {
	let Handle = Runtime.handle().clone();

	let _ = TAURI_HANDLE.set(Handle.clone());

	Handle
}

/// The runtime handle registered with Tauri's async runtime, once set.
static TAURI_HANDLE: OnceLock<tokio::runtime::Handle> = OnceLock::new();

/// The current Tokio handle, when this thread is inside a runtime.
pub fn Current() -> Option<tokio::runtime::Handle> {
	tokio::runtime::Handle::try_current().ok()
}

/// Whether a Tokio runtime is current on this thread.
pub fn Available() -> bool { Current().is_some() }

/// Drives `Future` to completion on the shared runtime.
pub fn Block_On<F: std::future::Future>(Future: F) -> F::Output {
	Shared().block_on(Future)
}

/// Drives `Future` to completion on a caller-owned runtime.
pub fn Block_On_Owned<F: std::future::Future>(
	Runtime: &tokio::runtime::Runtime,

	Future: F,
) -> F::Output {
	Runtime.block_on(Future)
}

use std::sync::OnceLock;
