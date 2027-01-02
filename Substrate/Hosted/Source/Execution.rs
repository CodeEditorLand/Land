//! # Hosted::Execution: one typed execution owner for in-process work
//!
//! ## Contract
//!
//! - One typed owner governs every in-process execution concern: the Tokio
//!   runtime topology (`Runtime::Shared`, `Runtime::Build`, `Runtime::Current`,
//!   `Runtime::Current_Thread`), the Tauri async-runtime registration handle
//!   (`Runtime::Tauri_Handle`, `Runtime::Tauri_Handle_Of`), the shared Rayon
//!   pool builder (`Rayon::Build`, `Rayon::Build_With`, `Rayon::Install`),
//!   bounded admission lanes (`Lane`, `Capacity`, `Handle`, `Global`, `InLane`,
//!   `Metrics`), the typed spawn policy (`Spawn`), the predictable best-effort
//!   vocabulary and bounded retry helper (`BestEffort`), and the typed recovery
//!   policy per operation class (`Recovery`), and the memory-aware adaptive
//!   worker budget (`Worker`: `Workload`, `Resources`, `Resolve`,
//!   `Resolve_Measured`, `Resolve_Raw`, `Resolve_Environment`, `Cargo_Jobs`).
//! - `Parallel`: the one bounded ordered in-process parallel map and walk
//!   (`Parallel_Map`, `Parallel_Try_Map`, `Map_Outcome`, `Walk_Files`): at most
//!   `Workers` scoped threads clamped by `Topology::MAX_WORKER_THREADS`, results
//!   reassembled in item order, lowest-index error wins and a cancelled flag
//!   stops admission. `Worker::Derivation_Workers` resolves the derivation
//!   workload worker count with the `LAND_DERIVER_WORKERS` override.
//! - `Topology` resolves pool sizes and thread names; `Environment` is the only
//!   execution-tuning reader and delegates to `Hosted::Environment::Read`, so
//!   this module contains no raw `std::env` access.
//! - `Worker` is the one sizing rule for bounded pools: adaptive defaults from
//!   available parallelism and available memory with per-workload working-set
//!   estimates, plus explicit overrides clamped to CPU parallelism; no pool
//!   oversubscribes CPU or memory by default.
//! - `Spawn::Async`, `Spawn::Try_Async`, `Spawn::Blocking`,
//!   `Spawn::Try_Blocking`, `Spawn::Scoped`, `Spawn::Thread`,
//!   `Spawn::Detached`, `Spawn::Owned`, `Spawn::Tauri`,
//!   `Spawn::Tauri_Blocking`, `Spawn::Cancellable`, `Spawn::Timed` and
//!   `Spawn::Submit` are the only first-party spawn entry points; raw
//!   `tokio::spawn`, `tokio::task::spawn_blocking`, Tokio runtime builders and
//!   Rayon pool builders belong here. The `Execution_Spawn` ratchet enforces
//!   this for every file outside `Substrate/Hosted/Source/Execution*`.
//! - Cancellation is cooperative through the one `Hosted::Time::Scope::Scope` tree
//!   (aliased `Cancellation`), so spawn policies inherit typed reasons,
//!   parent/child propagation and monotonic deadlines; backpressure is explicit
//!   (`Backpressure::Wait` or `Backpressure::Refuse`); every lane records
//!   capacity, active, waiting, submitted, completed, panicked, dropped,
//!   rejected, blocking and direct-spawn counters.
//! - `Hosted::Execution::BestEffort` is the one copy of the vocabulary, retry
//!   policy and counters; Reactor imports `RetryPolicy` directly and implements
//!   its `AttemptPolicy` hook for it instead of keeping a second policy or
//!   re-export facade.
//! - `Tauri_Handle` / `Tauri_Handle_Of` name the only Tokio handle Mountain
//!   passes to `tauri::async_runtime::set` before Tauri's first async use;
//!   `Tauri_Handle_Of` records that handle once so `Spawn::Tauri` and
//!   `Spawn::Tauri_Blocking` schedule on the same runtime without a current
//!   runtime context.
//!
//! ## Limits
//!
//! - Native targets only; wasm builds omit this module.
//! - `Global` lanes live for the process lifetime; capacities are fixed at
//!   handle creation (the global handle reads its overrides once on first use).
//! - Lane priority orders admission only; Tokio still schedules continuations.
//! - A dropped `JoinHandle` detaches an admitted task; it does not abort it.
//! - `Hosted` cannot depend on Tauri; Mountain performs the `set` call with the
//!   handle this owner returns.
//! - `Tauri_Handle_Of` records the first handle only; Mountain registers its
//!   process-lifetime runtime so `Spawn::Tauri`/`Spawn::Tauri_Blocking` remain
//!   valid for every caller.
//!
//! Schema index: this file declares its children and owns no definition of its
//! own.

pub mod BestEffort;

pub mod Capacity;

pub mod Environment;

pub mod Global;

pub mod Handle;

pub mod InLane;

pub mod Lane;

pub mod Metrics;

pub mod Parallel;

pub mod Rayon;

pub mod Recovery;

pub mod Runtime;

pub mod Spawn;

pub mod Topology;

pub mod Worker;
