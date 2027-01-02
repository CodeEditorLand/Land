//! # Store::Foundation::Vocabulary::Marker: the markers and placeholders the Rest rewrite programs use
//!
//! Used by: Rest (`Rewrite::Shapes::Program`, `Rewrite::Resource::Loader`,
//! `Rewrite::Resource::Worker`, `Rewrite::Resource::OutputFolder`); the TS
//! programs under `Element/Rest/Configuration/Source/Rewrite/Program` author
//! the same mark names.
//!
//! ## Contract
//!
//! - Declares one leaf per constant of the `Marker` vocabulary; each leaf holds
//!   one nameless `Const` naming its exact value. Leaves: `Program_Anchor`,
//!   `Boot`, `Checkpoint`, `Enablement`, `Override_Config`, `Override_Storage`,
//!   `Titlebar_Drag`, `Payload_WebView`, `Payload_Lazy_Paint`,
//!   `Payload_Interactivity`, `Payload_Paint_Prime`, `Payload_Mac_Titlebar`,
//!   `Payload_Titlebar_Icon`, `Payload_Part_Z`, `Payload_Telemetry_Off`,
//!   `Payload_Polling`, `Payload_Eager_Lifecycle`, `Payload_Eager_Activation`,
//!   `Payload_Eager_Idle`, `Payload_Editor_GPU`, `Payload_Terminal_GPU`,
//!   `Payload_Polyfill_Telemetry`, `Payload_Polyfill_File_Protocol`,
//!   `Payload_Polyfill_IPC`, `Payload_Polyfill_Process`, `Loader`,
//!   `Secret_Storage_Provider`, `Secret_Storage_Provider_Global`, `Worker`,
//!   `Output_Folder_Catch`, `Icon_Stylesheet`, `Icon_Theme`,
//!   `Icon_Theme_Storage`, `Error_Rejection`, `Error_Global`,
//!   `Sequential_Loader`, `Boot_Resolve_Config`, `Boot_Setup_NLS`,
//!   `Boot_Import_Module`, `Boot_Import_Done`, `Boot_Main_Done`,
//!   `Boot_Main_Error`, `Boot_Phase`.
//!
//! ## Limits
//!
//! - Each leaf is a constant declaration; no runtime behavior.

#[path = "Marker/Program_Anchor.rs"]
pub mod Program_Anchor;

#[path = "Marker/Boot.rs"]
pub mod Boot;

#[path = "Marker/Checkpoint.rs"]
pub mod Checkpoint;

#[path = "Marker/Enablement.rs"]
pub mod Enablement;

#[path = "Marker/Override_Config.rs"]
pub mod Override_Config;

#[path = "Marker/Override_Storage.rs"]
pub mod Override_Storage;

#[path = "Marker/Titlebar_Drag.rs"]
pub mod Titlebar_Drag;

#[path = "Marker/Payload_WebView.rs"]
pub mod Payload_WebView;

#[path = "Marker/Payload_Lazy_Paint.rs"]
pub mod Payload_Lazy_Paint;

#[path = "Marker/Payload_Interactivity.rs"]
pub mod Payload_Interactivity;

#[path = "Marker/Payload_Paint_Prime.rs"]
pub mod Payload_Paint_Prime;

#[path = "Marker/Payload_Mac_Titlebar.rs"]
pub mod Payload_Mac_Titlebar;

#[path = "Marker/Payload_Titlebar_Icon.rs"]
pub mod Payload_Titlebar_Icon;

#[path = "Marker/Payload_Part_Z.rs"]
pub mod Payload_Part_Z;

#[path = "Marker/Payload_Telemetry_Off.rs"]
pub mod Payload_Telemetry_Off;

#[path = "Marker/Payload_Polling.rs"]
pub mod Payload_Polling;

#[path = "Marker/Payload_Eager_Lifecycle.rs"]
pub mod Payload_Eager_Lifecycle;

#[path = "Marker/Payload_Eager_Activation.rs"]
pub mod Payload_Eager_Activation;

#[path = "Marker/Payload_Eager_Idle.rs"]
pub mod Payload_Eager_Idle;

#[path = "Marker/Payload_Editor_GPU.rs"]
pub mod Payload_Editor_GPU;

#[path = "Marker/Payload_Terminal_GPU.rs"]
pub mod Payload_Terminal_GPU;

#[path = "Marker/Payload_Polyfill_Telemetry.rs"]
pub mod Payload_Polyfill_Telemetry;

#[path = "Marker/Payload_Polyfill_File_Protocol.rs"]
pub mod Payload_Polyfill_File_Protocol;

#[path = "Marker/Payload_Polyfill_IPC.rs"]
pub mod Payload_Polyfill_IPC;

#[path = "Marker/Payload_Polyfill_Process.rs"]
pub mod Payload_Polyfill_Process;

#[path = "Marker/Loader.rs"]
pub mod Loader;

#[path = "Marker/Secret_Storage_Provider.rs"]
pub mod Secret_Storage_Provider;

#[path = "Marker/Secret_Storage_Provider_Global.rs"]
pub mod Secret_Storage_Provider_Global;

#[path = "Marker/Worker.rs"]
pub mod Worker;

#[path = "Marker/Output_Folder_Catch.rs"]
pub mod Output_Folder_Catch;

#[path = "Marker/Icon_Stylesheet.rs"]
pub mod Icon_Stylesheet;

#[path = "Marker/Icon_Theme.rs"]
pub mod Icon_Theme;

#[path = "Marker/Icon_Theme_Storage.rs"]
pub mod Icon_Theme_Storage;

#[path = "Marker/Error_Rejection.rs"]
pub mod Error_Rejection;

#[path = "Marker/Error_Global.rs"]
pub mod Error_Global;

#[path = "Marker/Sequential_Loader.rs"]
pub mod Sequential_Loader;

#[path = "Marker/Boot_Resolve_Config.rs"]
pub mod Boot_Resolve_Config;

#[path = "Marker/Boot_Setup_NLS.rs"]
pub mod Boot_Setup_NLS;

#[path = "Marker/Boot_Import_Module.rs"]
pub mod Boot_Import_Module;

#[path = "Marker/Boot_Import_Done.rs"]
pub mod Boot_Import_Done;

#[path = "Marker/Boot_Main_Done.rs"]
pub mod Boot_Main_Done;

#[path = "Marker/Boot_Main_Error.rs"]
pub mod Boot_Main_Error;

#[path = "Marker/Boot_Phase.rs"]
pub mod Boot_Phase;
