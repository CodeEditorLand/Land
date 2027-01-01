//! # Hosted::Debounce: bounded latest-value coalescing with generation-checked ticks
//!
//! ## Contract
//!
//! - `Options::Struct`: `Delay` (how long an entry waits after its latest
//!   submission before it is ready) and `Capacity` (maximum pending keys,
//!   clamped to at least one). `Options::New(Delay, Capacity)` and `Default`
//!   (100 ms, 1024 keys) build it.
//! - `Coalescer::Struct<Key, Value>`: the single owner of pending keyed work.
//!   One entry per key; a newer `Submit` for a pending key replaces the value
//!   in place (latest value wins), resets its deadline to `Uptime() + Delay`
//!   and counts a coalesce. A new key is admitted only while fewer than
//!   `Capacity` keys are pending; otherwise the submission is refused as `Full`
//!   and counted (drop-newest policy, no eviction). `New(Options)` reads the
//!   shared `Hosted::Time::System_Clock`; `With_Clock(Options, Clock)` injects
//!   any `Hosted::Time::Clock` (tests pass a `Manual_Clock`).
//! - `Coalescer::Submit(Key, Value) -> Submit_Outcome`: `Accepted`,
//!   `Coalesced`, `Full` or `Closed`; `Submit_At(Key, Value, At)` measures from
//!   an explicit monotonic uptime reading for owners restoring already-aged
//!   entries after an admission refusal.
//! - `Coalescer::Get(&Key) -> Option<&Value>`: read-only view of a pending
//!   value for an owner that merges the previous value before `Submit`.
//! - `Coalescer::Arm_After() -> Option<Arm>`: the earliest remaining delay and
//!   the generation a timer must carry, or `None` when closed or empty.
//! - `Coalescer::Tick(Generation) -> Tick_Outcome`: a tick whose generation
//!   does not equal the current generation is rejected as `Stale` and counted;
//!   a tick on a closed coalescer is `Closed`; a matching tick always advances
//!   the generation (consuming the timer that fired). It then removes every
//!   entry whose deadline is at or before the clock's uptime and returns `Ready
//!   { Entries }` in ascending key order, or `Pending` when nothing is ready
//!   yet (an early or extended timer). The caller re-arms with `Arm_After()`
//!   after either accepted tick.
//! - `Coalescer::Flush() -> Vec<(Key, Value)>`: manual drain (for a forced
//!   drain or shutdown) of every pending entry in ascending key order; it
//!   advances the generation so an already-armed timer's tick is `Stale`.
//! - `Coalescer::Dispose() -> Dispose_Outcome`: permanently closes the
//!   coalescer, advances the generation, discards pending entries and counts
//!   them; later `Submit`s are `Closed`, `Tick`s are `Closed`, `Arm_After` is
//!   `None` and `Flush` is empty.
//! - `Timer::Struct`: owns at most one Tokio timer task. `Arm(Delay,
//!   Generation, Wake)` aborts any previous task and spawns a new sleep that
//!   invokes `Wake(Generation)` once; it returns `false` without spawning when
//!   disposed or when called outside a Tokio runtime. `Disarm()` aborts and
//!   forgets the task; `Dispose()` also refuses later arms; `Drop` disarms.
//! - `Stats::FactScanStatsRow`: cumulative saturating counters (`Accepted`,
//!   `Coalesced`, `Rejected_Full`, `Rejected_Closed`, `Ticks`, `Stale_Ticks`,
//!   `Idle_Ticks`, `Flushes`, `Manual_Flushes`, `Flushed_Entries`,
//!   `Discarded_Entries`) plus gauges (`Pending`, `Generation`, `Closed`).
//!
//! ## Limits
//!
//! - The coalescer never sleeps, spawns or awaits: it reads monotonic uptime
//!   from its injected `Hosted::Time::Clock` and the owner hands `Arm` to
//!   `Timer`. This keeps ticks deterministic with a `Manual_Clock` and lets an
//!   actor own the timer inside its own lifecycle.
//! - Values are replaced, never merged; an owner that needs a merge (for
//!   example maximum change kind) folds the old value into the new one before
//!   calling `Submit`.
//! - The sliding deadline restarts on every accepted `Submit` for that key; a
//!   timer that fires before the new deadline returns `Pending` and is re-armed
//!   for the remaining delay.
//! - `Timer::Arm` requires a Tokio runtime context at call time; the timer task
//!   is detached and only reachable through the owning `Timer`, which aborts it
//!   on re-arm, dispose or drop.

#[path = "Debounce/Arm.rs"]
mod Arm_Impl;

pub use Arm_Impl::Arm;

#[path = "Debounce/Coalescer.rs"]
mod Coalescer_Impl;

pub use Coalescer_Impl::Coalescer;

#[path = "Debounce/Dispose_Outcome.rs"]
mod Dispose_Outcome_Impl;

pub use Dispose_Outcome_Impl::Dispose_Outcome;

#[path = "Debounce/Options.rs"]
mod Options_Impl;

pub use Options_Impl::Options;

#[path = "Debounce/Stats.rs"]
mod Stats_Impl;

pub use Stats_Impl::Stats;

#[path = "Debounce/Submit_Outcome.rs"]
mod Submit_Outcome_Impl;

pub use Submit_Outcome_Impl::Submit_Outcome;

#[path = "Debounce/Tick_Outcome.rs"]
mod Tick_Outcome_Impl;

pub use Tick_Outcome_Impl::Tick_Outcome;

#[path = "Debounce/Timer.rs"]
mod Timer_Impl;

pub use Timer_Impl::Timer;
