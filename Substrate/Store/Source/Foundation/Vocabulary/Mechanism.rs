//! # Store::Foundation::Vocabulary::Mechanism: the mechanism ids the surface inventory enumerates
//!
//! Used by: Store (`Mechanism` rows, `Surface` ids, inventory projections),
//! Maintain (inventory projections), Rest (Fact collectors name the mechanism
//! they feed).
//!
//! ## Contract
//!
//! - Declares one leaf per constant of the `Mechanism` vocabulary; each leaf
//!   holds one nameless `Const` naming its exact value.
//!   Leaves: `Get_Channel`, `Channel_Registration`,
//!   `Register_Main_Process_Remote_Service`,
//!   `Register_Shared_Process_Remote_Service`, `IPC_Renderer`, `Channel_Call`,
//!   `Create_Proxy_Identifier`, `Register_Command`, `Register_Keybinding_Rule`,
//!   `Append_Menu_Item`, `Register_Extension_Point`, `Service_Decorator`,
//!   `Contributes`, `Tauri_Command`, `VSCode_API`, `Sky_Channel`,
//!   `Mountain_IPC_Invoke`, `Host_Port`, `Proxy_Method`, `Route`, `Boundary`.
//!
//! ## Limits
//!
//! - Each leaf is a constant declaration; no runtime behavior.

pub mod Get_Channel;
pub mod Channel_Registration;
pub mod Register_Main_Process_Remote_Service;
pub mod Register_Shared_Process_Remote_Service;
pub mod IPC_Renderer;
pub mod Channel_Call;
pub mod Create_Proxy_Identifier;
pub mod Register_Command;
pub mod Register_Keybinding_Rule;
pub mod Append_Menu_Item;
pub mod Register_Extension_Point;
pub mod Service_Decorator;
pub mod Contributes;
pub mod Tauri_Command;
pub mod VSCode_API;
pub mod Sky_Channel;
pub mod Mountain_IPC_Invoke;
pub mod Host_Port;
pub mod Proxy_Method;
pub mod Route;
pub mod Boundary;
