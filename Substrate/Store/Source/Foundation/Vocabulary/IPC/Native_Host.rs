//! # Store::Foundation::Vocabulary::IPC::Native_Host: the `nativeHost` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Native_Host` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Close_Window;
pub mod Exit;
pub mod Find_Free_Port;
pub mod Focus_Window;
pub mod Get_Active_Window_ID;
pub mod Get_Current_Thermal_State;
pub mod Get_Cursor_Screen_Point;
pub mod Get_Environment_Paths;
pub mod Get_OS_Color_Scheme;
pub mod Get_OS_Properties;
pub mod Get_OS_Statistics;
pub mod Get_OS_Virtual_Machine_Hint;
pub mod Get_Process_ID;
pub mod Get_System_Idle_State;
pub mod Get_System_Idle_Time;
pub mod Get_Web_Socket_Config;
pub mod Get_Window_Count;
pub mod Get_Windows;
pub mod Has_Clipboard;
pub mod Has_WSL_Feature_Installed;
pub mod Install_Shell_Command;
pub mod Is_Admin;
pub mod Is_Full_Screen;
pub mod Is_Maximized;
pub mod Is_On_Battery_Power;
pub mod Is_Port_Free;
pub mod Is_Power_Save_Blocker_Started;
pub mod Is_Running_Under_ARM64_Translation;
pub mod Is_Window_Always_On_Top;
pub mod Kill_Process;
pub mod Load_Certificates;
pub mod Lookup_Authorization;
pub mod Lookup_Kerberos_Authorization;
pub mod Maximize_Window;
pub mod Merge_All_Window_Tabs;
pub mod Minimize_Window;
pub mod Move_Item_To_Trash;
pub mod Move_Window_Tab_To_New_Window;
pub mod Move_Window_Top;
pub mod New_Window_Tab;
pub mod Notify_Ready;
pub mod On_Did_Change_Maximize_State;
pub mod Open_Agents_Window;
pub mod Open_Auxiliary_Window;
pub mod Open_Dev_Tools;
pub mod Open_Dev_Tools_Window;
pub mod Open_External;
pub mod Pick_File_And_Open;
pub mod Pick_File_Folder_And_Open;
pub mod Pick_Folder_And_Open;
pub mod Pick_Workspace_And_Open;
pub mod Position_Window;
pub mod Quit;
pub mod Read_Clipboard_Buffer;
pub mod Read_Clipboard_Find_Text;
pub mod Read_Clipboard_Text;
pub mod Read_Image;
pub mod Relaunch;
pub mod Reload;
pub mod Resolve_Proxy;
pub mod Save_Window_Splash;
pub mod Set_Background_Throttling;
pub mod Set_Document_Edited;
pub mod Set_Minimum_Size;
pub mod Set_Represented_Filename;
pub mod Set_Title;
pub mod Set_Window_Always_On_Top;
pub mod Show_Item_In_Folder;
pub mod Show_Message_Box;
pub mod Show_Next_Window_Tab;
pub mod Show_Open_Dialog;
pub mod Show_Previous_Window_Tab;
pub mod Show_Save_Dialog;
pub mod Start_Power_Save_Blocker;
pub mod Stop_Power_Save_Blocker;
pub mod Toggle_Dev_Tools;
pub mod Toggle_Full_Screen;
pub mod Toggle_Window_Always_On_Top;
pub mod Toggle_Window_Tabs_Bar;
pub mod Trigger_Paste;
pub mod Uninstall_Shell_Command;
pub mod Unmaximize_Window;
pub mod Update_Touch_Bar;
pub mod Update_Window_Accent_Color;
pub mod Update_Window_Controls;
pub mod Write_Clipboard_Buffer;
pub mod Write_Clipboard_Find_Text;
pub mod Write_Clipboard_Text;
