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
//!   one nameless `Const` naming its exact value.
//!   Leaves: `Program_Anchor`, `Boot`, `Checkpoint`, `Enablement`,
//!   `Override_Config`, `Override_Storage`, `Titlebar_Drag`, `Payload_WebView`,
//!   `Payload_Lazy_Paint`, `Payload_Interactivity`, `Payload_Paint_Prime`,
//!   `Payload_Mac_Titlebar`, `Payload_Titlebar_Icon`, `Payload_Part_Z`,
//!   `Payload_Telemetry_Off`, `Payload_Polling`, `Payload_Eager_Lifecycle`,
//!   `Payload_Eager_Activation`, `Payload_Eager_Idle`, `Payload_Editor_GPU`,
//!   `Payload_Terminal_GPU`, `Payload_Polyfill_Telemetry`,
//!   `Payload_Polyfill_File_Protocol`, `Payload_Polyfill_IPC`,
//!   `Payload_Polyfill_Process`, `Loader`, `Secret_Storage_Provider`,
//!   `Secret_Storage_Provider_Global`, `Worker`, `Output_Folder_Catch`,
//!   `Icon_Stylesheet`, `Icon_Theme`, `Icon_Theme_Storage`, `Error_Rejection`,
//!   `Error_Global`, `Sequential_Loader`, `Boot_Resolve_Config`,
//!   `Boot_Setup_NLS`, `Boot_Import_Module`, `Boot_Import_Done`,
//!   `Boot_Main_Done`, `Boot_Main_Error`, `Boot_Phase`.
//!
//! ## Limits
//!
//! - Each leaf is a constant declaration; no runtime behavior.

pub mod Program_Anchor;
pub mod Boot;
pub mod Checkpoint;
pub mod Enablement;
pub mod Override_Config;
pub mod Override_Storage;
pub mod Titlebar_Drag;
pub mod Payload_WebView;
pub mod Payload_Lazy_Paint;
pub mod Payload_Interactivity;
pub mod Payload_Paint_Prime;
pub mod Payload_Mac_Titlebar;
pub mod Payload_Titlebar_Icon;
pub mod Payload_Part_Z;
pub mod Payload_Telemetry_Off;
pub mod Payload_Polling;
pub mod Payload_Eager_Lifecycle;
pub mod Payload_Eager_Activation;
pub mod Payload_Eager_Idle;
pub mod Payload_Editor_GPU;
pub mod Payload_Terminal_GPU;
pub mod Payload_Polyfill_Telemetry;
pub mod Payload_Polyfill_File_Protocol;
pub mod Payload_Polyfill_IPC;
pub mod Payload_Polyfill_Process;
pub mod Loader;
pub mod Secret_Storage_Provider;
pub mod Secret_Storage_Provider_Global;
pub mod Worker;
pub mod Output_Folder_Catch;
pub mod Icon_Stylesheet;
pub mod Icon_Theme;
pub mod Icon_Theme_Storage;
pub mod Error_Rejection;
pub mod Error_Global;
pub mod Sequential_Loader;
pub mod Boot_Resolve_Config;
pub mod Boot_Setup_NLS;
pub mod Boot_Import_Module;
pub mod Boot_Import_Done;
pub mod Boot_Main_Done;
pub mod Boot_Main_Error;
pub mod Boot_Phase;
