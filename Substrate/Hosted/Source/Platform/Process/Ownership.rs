//! # Hosted::Platform::Process::Ownership: child process ownership policy, leases, named lease registry and exit release
//!
//! ## Contract
//!
//! - `Policy::Enum`: `Owned` children are killed with their whole tree when the
//!   lease is dropped or the host exits; `Detached` children are explicitly
//!   allowed to outlive the host and are never signalled by this module.
//! - `Lease::Struct`: the lease record with `Attach`, `PID`, `Policy`, `Grace`,
//!   `Usage`, `Is_Detached`, `Is_Enforced`, `Terminate` and `ImplDrop` method
//!   leaves; Windows retains a kill-on-close job handle, Unix terminates the
//!   process group, and dropping an owned lease releases it.
//! - `Registry`: the process-wide named lease table (`Held`, `Lock`, `Hold`,
//!   `Release`, `Release_PID`, `Release_All`, `Has`, `PID`). `Hold` replaces a
//!   same-named lease (returning the previous one so dropping it terminates the
//!   old owned process); `Release` removes and drops one lease; `Release_PID`
//!   removes and drops it only when the stored lease still names that PID, so a
//!   late reaper or hard kill cannot drop a newer lease for the same name;
//!   `Release_All` drains and drops every lease, which terminates all owned
//!   children and leaves detached ones running.
//! - `Install_Exit_Hook::Fn`: idempotently chains the process panic hook so a
//!   panic calls `Registry::Release_All::Fn` before the previous hook runs, and
//!   on Unix registers an atexit handler for `std::process::exit`; Windows
//!   normal and forced exits are covered by the job handles themselves.
//! - `Unix_At_Exit::Fn`: the `atexit` callback registered by
//!   `Install_Exit_Hook::Fn`.
//!
//! ## Limits
//!
//! - Windows job assignment happens immediately after spawn; a descendant
//!   created in the narrow interval before `AssignProcessToJobObject` could
//!   escape the job (owned callers assign before forwarding IO or awaiting
//!   work). `Terminate_Tree` covers existing descendants through the parent
//!   snapshot even when the job assignment failed.
//! - `Registry` is in-process only; it does not coordinate across Mountain
//!   instances. Cross-instance safety comes from `Sweep::Sweep_Listener::Fn`
//!   requiring the image, command line and creation-time bound to match a
//!   pre-existing stale owner.
//!
//! Schema index: this file declares its children; `Policy` is the closed
//! ownership enum, `Lease` the lease record, `Registry` the named table,
//! `Install_Exit_Hook` the panic/exit hook and `Unix_At_Exit` the Unix
//! callback.

pub mod Install_Exit_Hook;

pub mod Lease;

pub mod Policy;

pub mod Registry;

pub mod Unix_At_Exit;
