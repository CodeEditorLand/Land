//! # Store::Foundation::Vocabulary::Plane: the planes a mechanism can belong to
//!
//! Used by: Store (`Mechanism` rows, `Surface` ids), Maintain (inventory
//! projections).
//!
//! ## Contract
//!
//! - Declares one leaf per constant of the `Plane` vocabulary; each leaf holds
//!   one nameless `Const` naming its exact value. Leaves: `Renderer_Main`,
//!   `Renderer_Ext_Host`, `Ext_Host_Main`, `Shared_Process`, `Sky_Bridge`,
//!   `Tauri`, `Contribution`, `Service`, `Host`, `Artifact`, `Proxy`, `Route`,
//!   `Boundary`.
//!
//! ## Limits
//!
//! - Each leaf is a constant declaration; no runtime behavior.

#[path = "Plane/Renderer_Main.rs"]
pub mod Renderer_Main;

#[path = "Plane/Renderer_Ext_Host.rs"]
pub mod Renderer_Ext_Host;

#[path = "Plane/Ext_Host_Main.rs"]
pub mod Ext_Host_Main;

#[path = "Plane/Shared_Process.rs"]
pub mod Shared_Process;

#[path = "Plane/Sky_Bridge.rs"]
pub mod Sky_Bridge;

#[path = "Plane/Tauri.rs"]
pub mod Tauri;

#[path = "Plane/Contribution.rs"]
pub mod Contribution;

#[path = "Plane/Service.rs"]
pub mod Service;

#[path = "Plane/Host.rs"]
pub mod Host;

#[path = "Plane/Artifact.rs"]
pub mod Artifact;

#[path = "Plane/Proxy.rs"]
pub mod Proxy;

#[path = "Plane/Route.rs"]
pub mod Route;

#[path = "Plane/Boundary.rs"]
pub mod Boundary;
