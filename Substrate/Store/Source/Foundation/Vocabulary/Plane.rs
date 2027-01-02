//! # Store::Foundation::Vocabulary::Plane: the planes a mechanism can belong to
//!
//! Used by: Store (`Mechanism` rows, `Surface` ids), Maintain (inventory
//! projections).
//!
//! ## Contract
//!
//! - Declares one leaf per constant of the `Plane` vocabulary; each leaf holds
//!   one nameless `Const` naming its exact value.
//!   Leaves: `Renderer_Main`, `Renderer_Ext_Host`, `Ext_Host_Main`,
//!   `Shared_Process`, `Sky_Bridge`, `Tauri`, `Contribution`, `Service`,
//!   `Host`, `Artifact`, `Proxy`, `Route`, `Boundary`.
//!
//! ## Limits
//!
//! - Each leaf is a constant declaration; no runtime behavior.

pub mod Renderer_Main;
pub mod Renderer_Ext_Host;
pub mod Ext_Host_Main;
pub mod Shared_Process;
pub mod Sky_Bridge;
pub mod Tauri;
pub mod Contribution;
pub mod Service;
pub mod Host;
pub mod Artifact;
pub mod Proxy;
pub mod Route;
pub mod Boundary;
