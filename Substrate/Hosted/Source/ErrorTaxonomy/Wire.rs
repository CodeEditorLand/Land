//! # Hosted::ErrorTaxonomy::Wire: the gRPC, HTTP, Tauri and RPC reverse mappings
//!
//! ## Contract
//!
//! - `gRPC_Fallback::Fn` and `HTTP_Fallback::Fn` map numeric statuses to
//!   canonical codes; `From_gRPC::Fn`, `From_HTTP::Fn`, `From_Tauri::Fn` and
//!   `From_RPC::Fn` resolve wire codes to the canonical row for that status.
//! - Unknown statuses resolve to `common.internal.unknown`.
//!
//! ## Limits
//!
//! - Pure tables; no transport, I/O or clock.

pub mod From_HTTP;

pub mod From_RPC;

pub mod From_Tauri;

pub mod From_gRPC;

pub mod HTTP_Fallback;

pub mod gRPC_Fallback;
