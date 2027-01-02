//! # Hosted::Watch: one event-driven, session-scoped, debounced watch primitive
//!
//! ## Contract
//!
//! - `Kind::Enum`: the closed change vocabulary (`Create`, `Modify`, `Remove`,
//!   `Rename`) with `As_Str` and `From_Str` for backend adapter mapping.
//! - `Event::Struct`: one path plus its `Kind`.
//! - `Ignore::Fn(Path, &[&str])`, `Ignore::Fn_Owned(Path, &[String])` and
//!   `Ignore::Default(Path) -> bool`: the shared skip predicate over default
//!   build/metadata segments; `true` means the event is ignored. Matching is
//!   ASCII case-insensitive on Windows and boundary-matched on both ends.
//! - `Session::Struct`: the single owner of pending watch work. It reuses
//!   `Hosted::Debounce::Coalescer::Coalescer` for bounded latest-value debounce, so
//!   `Options` (delay and capacity), generation-checked ticks, `Full`
//!   backpressure (drop-newest, no eviction) and `Dispose` are the debounce
//!   policy, not a second implementation.
//!   - `Submit(Event)` drops ignored paths as `Ignored` before they reach the
//!     coalescer; otherwise `Accepted`, `Coalesced`, `Full` or `Closed`.
//!   - `Arm_After()`, `Tick(Generation)` and `Flush()` return `Event`s in
//!     ascending path order; a stale generation is rejected.
//!   - `Dispose()` permanently closes the session, discards pending events and
//!     makes every later `Submit`/`Tick` closed.
//! - `Adapter::Struct<Deliver>`: the event-driven callback adapter. `Notify`
//!   feeds the session, `Drain` and `Flush` invoke `Deliver(Event)` once per
//!   ready event and count deliveries, and `Dispose` closes the session so the
//!   callback is never invoked after disposal.
//!
//! ## Limits
//!
//! - The primitive never sleeps, polls or spawns: deadlines use the session's
//!   injected `Hosted::Time::Clock` uptime and the owner arms
//!   `Hosted::Debounce::Timer::Timer` with `Arm_After`. A backend adapter (notify,
//!   CDP, build watcher) translates its raw event into `Event`.
//! - Values are replaced per path; the latest `Kind` wins.
//! - Disposal is scoped to the `Session` instance (one per watcher scope); a
//!   shared multi-session registry is the caller's ownership layer.

#[path = "Watch/Adapter.rs"]
mod Adapter_Impl;

pub use Adapter_Impl::Adapter;

#[path = "Watch/Event.rs"]
mod Event_Impl;

pub use Event_Impl::Event;

#[path = "Watch/Ignore.rs"]
pub mod Ignore_Impl;

pub use Ignore_Impl as Ignore;

#[path = "Watch/Kind.rs"]
mod Kind_Impl;

pub use Kind_Impl::Kind;

#[path = "Watch/Session.rs"]
mod Session_Impl;

pub use Session_Impl::Session;

#[path = "Watch/Submit_Outcome.rs"]
mod Submit_Outcome_Impl;

pub use Submit_Outcome_Impl::Submit_Outcome;

#[path = "Watch/Tick_Outcome.rs"]
mod Tick_Outcome_Impl;

pub use Tick_Outcome_Impl::Tick_Outcome;
