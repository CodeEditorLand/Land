//! # Store::Foundation::Vocabulary::IPC: the `MountainIPCInvoke` method names the shell dispatches
//!
//! Used by: Mountain (`Binary::IPC::InvokeCommand`), Rest (the Boot and
//! Enablement TS programs under `Rewrite/Program`).
//!
//! Wire ownership: every constant whose value is a Wind <-> Mountain channel
//! wire mirrors `Common::IPC::Channel` (`Element/Common/Configuration/Source/
//! Workbench/IPC/Channel.rs`), which owns the channel strings that `Codegen
//! Sync` mirrors to Wind's TypeScript registry. `Common` depends on `Store`, so
//! `Store` cannot import `Channel`; a constant here that names a channel MUST
//! hold the same value, guarded by `Common::Test::IPCVocabulary`
//! (`Element/Common/Test/IPCVocabulary.rs`).
//!
//! ## Contract
//!
//! - Declares one wire-namespace category module per namespace; each category
//!   declares one leaf per wire method.
//!
//! ## Limits
//!
//! - A constant in a leaf that names a channel MUST hold the same value as
//!   `Common::IPC::Channel`; `Common::Test::IPCVocabulary` guards parity.

#[path = "IPC/Mountain.rs"]
pub mod Mountain;

#[path = "IPC/Diagnostic.rs"]
pub mod Diagnostic;

#[path = "IPC/Lifecycle.rs"]
pub mod Lifecycle;

#[path = "IPC/Extensions.rs"]
pub mod Extensions;

#[path = "IPC/Git.rs"]
pub mod Git;

#[path = "IPC/History.rs"]
pub mod History;

#[path = "IPC/Label.rs"]
pub mod Label;

#[path = "IPC/Output.rs"]
pub mod Output;

#[path = "IPC/Search.rs"]
pub mod Search;

#[path = "IPC/Themes.rs"]
pub mod Themes;

#[path = "IPC/Workspaces.rs"]
pub mod Workspaces;

#[path = "IPC/Auth.rs"]
pub mod Auth;

#[path = "IPC/Browser_View.rs"]
pub mod Browser_View;

#[path = "IPC/Cocoon.rs"]
pub mod Cocoon;

#[path = "IPC/Commands.rs"]
pub mod Commands;

#[path = "IPC/Configuration.rs"]
pub mod Configuration;

#[path = "IPC/Debug.rs"]
pub mod Debug;

#[path = "IPC/Decorations.rs"]
pub mod Decorations;

#[path = "IPC/Editor.rs"]
pub mod Editor;

#[path = "IPC/Encryption.rs"]
pub mod Encryption;

#[path = "IPC/Env.rs"]
pub mod Env;

#[path = "IPC/Environment.rs"]
pub mod Environment;

#[path = "IPC/Extension_Host_Starter.rs"]
pub mod Extension_Host_Starter;

#[path = "IPC/Extension_Host_Debug_Service.rs"]
pub mod Extension_Host_Debug_Service;

#[path = "IPC/Extension_Lock.rs"]
pub mod Extension_Lock;

#[path = "IPC/File.rs"]
pub mod File;

#[path = "IPC/File_Managed_Settings.rs"]
pub mod File_Managed_Settings;

#[path = "IPC/Keybinding.rs"]
pub mod Keybinding;

#[path = "IPC/Language.rs"]
pub mod Language;

#[path = "IPC/Languages.rs"]
pub mod Languages;

#[path = "IPC/Local_PTY.rs"]
pub mod Local_PTY;

#[path = "IPC/Log.rs"]
pub mod Log;

#[path = "IPC/Logger.rs"]
pub mod Logger;

#[path = "IPC/Menubar.rs"]
pub mod Menubar;

#[path = "IPC/Model.rs"]
pub mod Model;

#[path = "IPC/Native.rs"]
pub mod Native;

#[path = "IPC/Native_Host.rs"]
pub mod Native_Host;

#[path = "IPC/Native_Managed_Settings.rs"]
pub mod Native_Managed_Settings;

#[path = "IPC/Notification.rs"]
pub mod Notification;

#[path = "IPC/Process.rs"]
pub mod Process;

#[path = "IPC/Progress.rs"]
pub mod Progress;

#[path = "IPC/Quick_Input.rs"]
pub mod Quick_Input;

#[path = "IPC/SCM.rs"]
pub mod SCM;

#[path = "IPC/Storage.rs"]
pub mod Storage;

#[path = "IPC/Secrets.rs"]
pub mod Secrets;

#[path = "IPC/Tasks.rs"]
pub mod Tasks;

#[path = "IPC/Terminal.rs"]
pub mod Terminal;

#[path = "IPC/Text.rs"]
pub mod Text;

#[path = "IPC/Text_File.rs"]
pub mod Text_File;

#[path = "IPC/Tree.rs"]
pub mod Tree;

#[path = "IPC/Update.rs"]
pub mod Update;

#[path = "IPC/URL.rs"]
pub mod URL;

#[path = "IPC/Window.rs"]
pub mod Window;

#[path = "IPC/Workbench.rs"]
pub mod Workbench;

#[path = "IPC/Working_Copy.rs"]
pub mod Working_Copy;

#[path = "IPC/Workspace.rs"]
pub mod Workspace;

#[path = "IPC/GitHub.rs"]
pub mod GitHub;

#[path = "IPC/Local_Transcription.rs"]
pub mod Local_Transcription;

#[path = "IPC/Language_Model_Endpoint.rs"]
pub mod Language_Model_Endpoint;
