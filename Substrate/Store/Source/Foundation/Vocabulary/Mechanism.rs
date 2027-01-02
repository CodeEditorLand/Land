//! # Store::Foundation::Vocabulary::Mechanism: the mechanism ids the surface inventory enumerates
//!
//! Used by: Store (`Mechanism` rows, `Surface` ids, inventory projections),
//! Maintain (inventory projections), Rest (Fact collectors name the mechanism
//! they feed).
//!
//! ## Contract
//!
//! - Declares one leaf per constant of the `Mechanism` vocabulary; each leaf
//!   holds one nameless `Const` naming its exact value. Leaves: `Get_Channel`,
//!   `Channel_Registration`, `Register_Main_Process_Remote_Service`,
//!   `Register_Shared_Process_Remote_Service`, `IPC_Renderer`, `Channel_Call`,
//!   `Create_Proxy_Identifier`, `Register_Command`, `Register_Keybinding_Rule`,
//!   `Append_Menu_Item`, `Register_Extension_Point`, `Service_Decorator`,
//!   `Contributes`, `Tauri_Command`, `VSCode_API`, `Sky_Channel`,
//!   `Mountain_IPC_Invoke`, `Host_Port`, `Proxy_Method`, `Route`, `Boundary`.
//!
//! ## Limits
//!
//! - Each leaf is a constant declaration; no runtime behavior.

#[path = "Mechanism/Get_Channel.rs"]
pub mod Get_Channel;

#[path = "Mechanism/Channel_Registration.rs"]
pub mod Channel_Registration;

#[path = "Mechanism/Register_Main_Process_Remote_Service.rs"]
pub mod Register_Main_Process_Remote_Service;

#[path = "Mechanism/Register_Shared_Process_Remote_Service.rs"]
pub mod Register_Shared_Process_Remote_Service;

#[path = "Mechanism/IPC_Renderer.rs"]
pub mod IPC_Renderer;

#[path = "Mechanism/Channel_Call.rs"]
pub mod Channel_Call;

#[path = "Mechanism/Create_Proxy_Identifier.rs"]
pub mod Create_Proxy_Identifier;

#[path = "Mechanism/Register_Command.rs"]
pub mod Register_Command;

#[path = "Mechanism/Register_Keybinding_Rule.rs"]
pub mod Register_Keybinding_Rule;

#[path = "Mechanism/Append_Menu_Item.rs"]
pub mod Append_Menu_Item;

#[path = "Mechanism/Register_Extension_Point.rs"]
pub mod Register_Extension_Point;

#[path = "Mechanism/Service_Decorator.rs"]
pub mod Service_Decorator;

#[path = "Mechanism/Contributes.rs"]
pub mod Contributes;

#[path = "Mechanism/Tauri_Command.rs"]
pub mod Tauri_Command;

#[path = "Mechanism/VSCode_API.rs"]
pub mod VSCode_API;

#[path = "Mechanism/Sky_Channel.rs"]
pub mod Sky_Channel;

#[path = "Mechanism/Mountain_IPC_Invoke.rs"]
pub mod Mountain_IPC_Invoke;

#[path = "Mechanism/Host_Port.rs"]
pub mod Host_Port;

#[path = "Mechanism/Proxy_Method.rs"]
pub mod Proxy_Method;

#[path = "Mechanism/Route.rs"]
pub mod Route;

#[path = "Mechanism/Boundary.rs"]
pub mod Boundary;
