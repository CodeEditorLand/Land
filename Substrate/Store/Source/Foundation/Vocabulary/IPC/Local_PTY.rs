//! # Store::Foundation::Vocabulary::IPC::Local_PTY: the `localPty` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Local_PTY` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Accept_Detach_Instance_Reply;
pub mod Acknowledge_Data_Event;
pub mod Attach_To_Process;
pub mod Clear_Buffer;
pub mod Create_Process;
pub mod Detach_From_Process;
pub mod Dispose;
pub mod Free_Port_Kill_Process;
pub mod Get_Backend_OS;
pub mod Get_CWD;
pub mod Get_Default_System_Shell;
pub mod Get_Environment;
pub mod Get_Initial_CWD;
pub mod Get_Latency;
pub mod Get_Performance_Marks;
pub mod Get_Profiles;
pub mod Get_Revived_PTY_New_ID;
pub mod Get_Terminal_Layout_Info;
pub mod Get_WSL_Path;
pub mod Input;
pub mod Install_Auto_Reply;
pub mod List_Processes;
pub mod Orphan_Question_Reply;
pub mod Process_Binary;
pub mod Reduce_Connection_Grace_Time;
pub mod Refresh_Property;
pub mod Request_Detach_Instance;
pub mod Resize;
pub mod Revive_Terminal_Processes;
pub mod Send_Signal;
pub mod Serialize_Terminal_State;
pub mod Set_Active;
pub mod Set_CWD;
pub mod Set_Interacted;
pub mod Set_Next_Command_ID;
pub mod Set_Parent_Window;
pub mod Set_Shell_Integration_Active;
pub mod Set_Terminal_Layout_Info;
pub mod Set_Unicode_Version;
pub mod Shell_Execution_End;
pub mod Shell_Execution_Start;
pub mod Shutdown;
pub mod Shutdown_All;
pub mod Spawn;
pub mod Start;
pub mod Uninstall_All_Auto_Replies;
pub mod Update_Icon;
pub mod Update_Property;
pub mod Update_Title;
pub mod Write;
