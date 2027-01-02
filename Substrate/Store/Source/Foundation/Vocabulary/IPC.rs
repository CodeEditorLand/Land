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

pub mod Mountain;
pub mod Diagnostic;
pub mod Lifecycle;
pub mod Extensions;
pub mod Git;
pub mod History;
pub mod Label;
pub mod Output;
pub mod Search;
pub mod Themes;
pub mod Workspaces;
pub mod Auth;
pub mod Browser_View;
pub mod Cocoon;
pub mod Commands;
pub mod Configuration;
pub mod Debug;
pub mod Decorations;
pub mod Editor;
pub mod Encryption;
pub mod Env;
pub mod Environment;
pub mod Extension_Host_Starter;
pub mod Extension_Host_Debug_Service;
pub mod Extension_Lock;
pub mod File;
pub mod File_Managed_Settings;
pub mod Keybinding;
pub mod Language;
pub mod Languages;
pub mod Local_PTY;
pub mod Log;
pub mod Logger;
pub mod Menubar;
pub mod Model;
pub mod Native;
pub mod Native_Host;
pub mod Native_Managed_Settings;
pub mod Notification;
pub mod Process;
pub mod Progress;
pub mod Quick_Input;
pub mod SCM;
pub mod Storage;
pub mod Secrets;
pub mod Tasks;
pub mod Terminal;
pub mod Text;
pub mod Text_File;
pub mod Tree;
pub mod Update;
pub mod URL;
pub mod Window;
pub mod Workbench;
pub mod Working_Copy;
pub mod Workspace;
pub mod GitHub;
pub mod Local_Transcription;
pub mod Language_Model_Endpoint;
