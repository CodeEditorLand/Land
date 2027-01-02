//! # Hosted::File::Port: one typed file-operation contract with adapters
//!
//! ## Contract
//!
//! - `Kind::Enum` is the closed operation vocabulary: `Read`, `Write`, `Stat`,
//!   `Link_Stat`, `Read_Directory`, `Atomic_Replace`, `Glob`, `Canonical`,
//!   `Exists`, `Create_Directory`, `Delete`, `Rename` and `Copy`.
//! - `Request::PortRequestEnum` and `Response::PortResponseEnum` are the typed
//!   request/response shapes; `Error::PortErrorEnum` is the error taxonomy
//!   whose `Code` maps every variant to a stable `Hosted::ErrorTaxonomy` code.
//! - `Provider::PortProvider` is the one synchronous contract every adapter
//!   implements. `Local::PortLocal` is the local-disk adapter,
//!   `Virtual::PortVirtual` is the in-memory adapter and
//!   `Remote::PortRemoteRow` is the transport-backed adapter.
//! - `Async::PortAsync` is the asynchronous execution facet of the same typed
//!   contract: `Async::Adapter::Struct<P>` wraps any synchronous provider on
//!   Tokio's blocking pool and `Async::Remote::PortRemoteRow` adapts an
//!   asynchronous remote transport.
//! - `Watch::PortWatch` attaches a filtered `Hosted::Watch::Session::Session` to a root
//!   so watcher events use the same root/pattern containment as the port.
//! - `Local` reuses `Hosted::File::Writes::WriteAtomicBytes` for `Atomic_Replace` and
//!   `Hosted::File::Reads::Canonical::Resolve` for `Canonical`; both local and virtual
//!   `Glob` use `Hosted::Glob::Match_Segments` and local `Glob` walks with
//!   `Hosted::Walk::Files`.
//! - `MUST` keep every Element on this one contract instead of adding a
//!   per-Element file wrapper or a second atomic-write implementation.
//!
//! ## Limits
//!
//! - The contract is path-addressed (`PathBuf`), not URI-addressed; scheme
//!   dispatch and provider registration remain with the consumer that chooses
//!   the adapter.
//! - No streaming: reads, writes and listings are whole-value.
//! - `Async` is omitted on wasm targets because it uses Tokio's blocking pool.

pub mod Entry;

pub mod Entry_Kind;

pub mod Error;

pub mod Kind;

pub mod Local;

pub mod Metadata;

pub mod Provider;

pub mod Remote;

pub mod Request;

pub mod Response;

pub mod Virtual;

pub mod Watch;

#[cfg(not(target_family = "wasm"))]
pub mod Async;

#[cfg(test)]
mod Test;
