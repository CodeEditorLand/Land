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

#[path = "Local_PTY/Accept_Detach_Instance_Reply.rs"]
pub mod Accept_Detach_Instance_Reply;

#[path = "Local_PTY/Acknowledge_Data_Event.rs"]
pub mod Acknowledge_Data_Event;

#[path = "Local_PTY/Attach_To_Process.rs"]
pub mod Attach_To_Process;

#[path = "Local_PTY/Clear_Buffer.rs"]
pub mod Clear_Buffer;

#[path = "Local_PTY/Create_Process.rs"]
pub mod Create_Process;

#[path = "Local_PTY/Detach_From_Process.rs"]
pub mod Detach_From_Process;

#[path = "Local_PTY/Dispose.rs"]
pub mod Dispose;

#[path = "Local_PTY/Free_Port_Kill_Process.rs"]
pub mod Free_Port_Kill_Process;

#[path = "Local_PTY/Get_Backend_OS.rs"]
pub mod Get_Backend_OS;

#[path = "Local_PTY/Get_CWD.rs"]
pub mod Get_CWD;

#[path = "Local_PTY/Get_Default_System_Shell.rs"]
pub mod Get_Default_System_Shell;

#[path = "Local_PTY/Get_Environment.rs"]
pub mod Get_Environment;

#[path = "Local_PTY/Get_Initial_CWD.rs"]
pub mod Get_Initial_CWD;

#[path = "Local_PTY/Get_Latency.rs"]
pub mod Get_Latency;

#[path = "Local_PTY/Get_Performance_Marks.rs"]
pub mod Get_Performance_Marks;

#[path = "Local_PTY/Get_Profiles.rs"]
pub mod Get_Profiles;

#[path = "Local_PTY/Get_Revived_PTY_New_ID.rs"]
pub mod Get_Revived_PTY_New_ID;

#[path = "Local_PTY/Get_Terminal_Layout_Info.rs"]
pub mod Get_Terminal_Layout_Info;

#[path = "Local_PTY/Get_WSL_Path.rs"]
pub mod Get_WSL_Path;

#[path = "Local_PTY/Input.rs"]
pub mod Input;

#[path = "Local_PTY/Install_Auto_Reply.rs"]
pub mod Install_Auto_Reply;

#[path = "Local_PTY/List_Processes.rs"]
pub mod List_Processes;

#[path = "Local_PTY/Orphan_Question_Reply.rs"]
pub mod Orphan_Question_Reply;

#[path = "Local_PTY/Process_Binary.rs"]
pub mod Process_Binary;

#[path = "Local_PTY/Reduce_Connection_Grace_Time.rs"]
pub mod Reduce_Connection_Grace_Time;

#[path = "Local_PTY/Refresh_Property.rs"]
pub mod Refresh_Property;

#[path = "Local_PTY/Request_Detach_Instance.rs"]
pub mod Request_Detach_Instance;

#[path = "Local_PTY/Resize.rs"]
pub mod Resize;

#[path = "Local_PTY/Revive_Terminal_Processes.rs"]
pub mod Revive_Terminal_Processes;

#[path = "Local_PTY/Send_Signal.rs"]
pub mod Send_Signal;

#[path = "Local_PTY/Serialize_Terminal_State.rs"]
pub mod Serialize_Terminal_State;

#[path = "Local_PTY/Set_Active.rs"]
pub mod Set_Active;

#[path = "Local_PTY/Set_CWD.rs"]
pub mod Set_CWD;

#[path = "Local_PTY/Set_Interacted.rs"]
pub mod Set_Interacted;

#[path = "Local_PTY/Set_Next_Command_ID.rs"]
pub mod Set_Next_Command_ID;

#[path = "Local_PTY/Set_Parent_Window.rs"]
pub mod Set_Parent_Window;

#[path = "Local_PTY/Set_Shell_Integration_Active.rs"]
pub mod Set_Shell_Integration_Active;

#[path = "Local_PTY/Set_Terminal_Layout_Info.rs"]
pub mod Set_Terminal_Layout_Info;

#[path = "Local_PTY/Set_Unicode_Version.rs"]
pub mod Set_Unicode_Version;

#[path = "Local_PTY/Shell_Execution_End.rs"]
pub mod Shell_Execution_End;

#[path = "Local_PTY/Shell_Execution_Start.rs"]
pub mod Shell_Execution_Start;

#[path = "Local_PTY/Shutdown.rs"]
pub mod Shutdown;

#[path = "Local_PTY/Shutdown_All.rs"]
pub mod Shutdown_All;

#[path = "Local_PTY/Spawn.rs"]
pub mod Spawn;

#[path = "Local_PTY/Start.rs"]
pub mod Start;

#[path = "Local_PTY/Uninstall_All_Auto_Replies.rs"]
pub mod Uninstall_All_Auto_Replies;

#[path = "Local_PTY/Update_Icon.rs"]
pub mod Update_Icon;

#[path = "Local_PTY/Update_Property.rs"]
pub mod Update_Property;

#[path = "Local_PTY/Update_Title.rs"]
pub mod Update_Title;

#[path = "Local_PTY/Write.rs"]
pub mod Write;
