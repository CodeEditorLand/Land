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

#[path = "Native_Host/Close_Window.rs"]
pub mod Close_Window;

#[path = "Native_Host/Exit.rs"]
pub mod Exit;

#[path = "Native_Host/Find_Free_Port.rs"]
pub mod Find_Free_Port;

#[path = "Native_Host/Focus_Window.rs"]
pub mod Focus_Window;

#[path = "Native_Host/Get_Active_Window_ID.rs"]
pub mod Get_Active_Window_ID;

#[path = "Native_Host/Get_Current_Thermal_State.rs"]
pub mod Get_Current_Thermal_State;

#[path = "Native_Host/Get_Cursor_Screen_Point.rs"]
pub mod Get_Cursor_Screen_Point;

#[path = "Native_Host/Get_Environment_Paths.rs"]
pub mod Get_Environment_Paths;

#[path = "Native_Host/Get_OS_Color_Scheme.rs"]
pub mod Get_OS_Color_Scheme;

#[path = "Native_Host/Get_OS_Properties.rs"]
pub mod Get_OS_Properties;

#[path = "Native_Host/Get_OS_Statistics.rs"]
pub mod Get_OS_Statistics;

#[path = "Native_Host/Get_OS_Virtual_Machine_Hint.rs"]
pub mod Get_OS_Virtual_Machine_Hint;

#[path = "Native_Host/Get_Process_ID.rs"]
pub mod Get_Process_ID;

#[path = "Native_Host/Get_System_Idle_State.rs"]
pub mod Get_System_Idle_State;

#[path = "Native_Host/Get_System_Idle_Time.rs"]
pub mod Get_System_Idle_Time;

#[path = "Native_Host/Get_Web_Socket_Config.rs"]
pub mod Get_Web_Socket_Config;

#[path = "Native_Host/Get_Window_Count.rs"]
pub mod Get_Window_Count;

#[path = "Native_Host/Get_Windows.rs"]
pub mod Get_Windows;

#[path = "Native_Host/Has_Clipboard.rs"]
pub mod Has_Clipboard;

#[path = "Native_Host/Has_WSL_Feature_Installed.rs"]
pub mod Has_WSL_Feature_Installed;

#[path = "Native_Host/Install_Shell_Command.rs"]
pub mod Install_Shell_Command;

#[path = "Native_Host/Is_Admin.rs"]
pub mod Is_Admin;

#[path = "Native_Host/Is_Full_Screen.rs"]
pub mod Is_Full_Screen;

#[path = "Native_Host/Is_Maximized.rs"]
pub mod Is_Maximized;

#[path = "Native_Host/Is_On_Battery_Power.rs"]
pub mod Is_On_Battery_Power;

#[path = "Native_Host/Is_Port_Free.rs"]
pub mod Is_Port_Free;

#[path = "Native_Host/Is_Power_Save_Blocker_Started.rs"]
pub mod Is_Power_Save_Blocker_Started;

#[path = "Native_Host/Is_Running_Under_ARM64_Translation.rs"]
pub mod Is_Running_Under_ARM64_Translation;

#[path = "Native_Host/Is_Window_Always_On_Top.rs"]
pub mod Is_Window_Always_On_Top;

#[path = "Native_Host/Kill_Process.rs"]
pub mod Kill_Process;

#[path = "Native_Host/Load_Certificates.rs"]
pub mod Load_Certificates;

#[path = "Native_Host/Lookup_Authorization.rs"]
pub mod Lookup_Authorization;

#[path = "Native_Host/Lookup_Kerberos_Authorization.rs"]
pub mod Lookup_Kerberos_Authorization;

#[path = "Native_Host/Maximize_Window.rs"]
pub mod Maximize_Window;

#[path = "Native_Host/Merge_All_Window_Tabs.rs"]
pub mod Merge_All_Window_Tabs;

#[path = "Native_Host/Minimize_Window.rs"]
pub mod Minimize_Window;

#[path = "Native_Host/Move_Item_To_Trash.rs"]
pub mod Move_Item_To_Trash;

#[path = "Native_Host/Move_Window_Tab_To_New_Window.rs"]
pub mod Move_Window_Tab_To_New_Window;

#[path = "Native_Host/Move_Window_Top.rs"]
pub mod Move_Window_Top;

#[path = "Native_Host/New_Window_Tab.rs"]
pub mod New_Window_Tab;

#[path = "Native_Host/Notify_Ready.rs"]
pub mod Notify_Ready;

#[path = "Native_Host/On_Did_Change_Maximize_State.rs"]
pub mod On_Did_Change_Maximize_State;

#[path = "Native_Host/Open_Agents_Window.rs"]
pub mod Open_Agents_Window;

#[path = "Native_Host/Open_Auxiliary_Window.rs"]
pub mod Open_Auxiliary_Window;

#[path = "Native_Host/Open_Dev_Tools.rs"]
pub mod Open_Dev_Tools;

#[path = "Native_Host/Open_Dev_Tools_Window.rs"]
pub mod Open_Dev_Tools_Window;

#[path = "Native_Host/Open_External.rs"]
pub mod Open_External;

#[path = "Native_Host/Pick_File_And_Open.rs"]
pub mod Pick_File_And_Open;

#[path = "Native_Host/Pick_File_Folder_And_Open.rs"]
pub mod Pick_File_Folder_And_Open;

#[path = "Native_Host/Pick_Folder_And_Open.rs"]
pub mod Pick_Folder_And_Open;

#[path = "Native_Host/Pick_Workspace_And_Open.rs"]
pub mod Pick_Workspace_And_Open;

#[path = "Native_Host/Position_Window.rs"]
pub mod Position_Window;

#[path = "Native_Host/Quit.rs"]
pub mod Quit;

#[path = "Native_Host/Read_Clipboard_Buffer.rs"]
pub mod Read_Clipboard_Buffer;

#[path = "Native_Host/Read_Clipboard_Find_Text.rs"]
pub mod Read_Clipboard_Find_Text;

#[path = "Native_Host/Read_Clipboard_Text.rs"]
pub mod Read_Clipboard_Text;

#[path = "Native_Host/Read_Image.rs"]
pub mod Read_Image;

#[path = "Native_Host/Relaunch.rs"]
pub mod Relaunch;

#[path = "Native_Host/Reload.rs"]
pub mod Reload;

#[path = "Native_Host/Resolve_Proxy.rs"]
pub mod Resolve_Proxy;

#[path = "Native_Host/Save_Window_Splash.rs"]
pub mod Save_Window_Splash;

#[path = "Native_Host/Set_Background_Throttling.rs"]
pub mod Set_Background_Throttling;

#[path = "Native_Host/Set_Document_Edited.rs"]
pub mod Set_Document_Edited;

#[path = "Native_Host/Set_Minimum_Size.rs"]
pub mod Set_Minimum_Size;

#[path = "Native_Host/Set_Represented_Filename.rs"]
pub mod Set_Represented_Filename;

#[path = "Native_Host/Set_Title.rs"]
pub mod Set_Title;

#[path = "Native_Host/Set_Window_Always_On_Top.rs"]
pub mod Set_Window_Always_On_Top;

#[path = "Native_Host/Show_Item_In_Folder.rs"]
pub mod Show_Item_In_Folder;

#[path = "Native_Host/Show_Message_Box.rs"]
pub mod Show_Message_Box;

#[path = "Native_Host/Show_Next_Window_Tab.rs"]
pub mod Show_Next_Window_Tab;

#[path = "Native_Host/Show_Open_Dialog.rs"]
pub mod Show_Open_Dialog;

#[path = "Native_Host/Show_Previous_Window_Tab.rs"]
pub mod Show_Previous_Window_Tab;

#[path = "Native_Host/Show_Save_Dialog.rs"]
pub mod Show_Save_Dialog;

#[path = "Native_Host/Start_Power_Save_Blocker.rs"]
pub mod Start_Power_Save_Blocker;

#[path = "Native_Host/Stop_Power_Save_Blocker.rs"]
pub mod Stop_Power_Save_Blocker;

#[path = "Native_Host/Toggle_Dev_Tools.rs"]
pub mod Toggle_Dev_Tools;

#[path = "Native_Host/Toggle_Full_Screen.rs"]
pub mod Toggle_Full_Screen;

#[path = "Native_Host/Toggle_Window_Always_On_Top.rs"]
pub mod Toggle_Window_Always_On_Top;

#[path = "Native_Host/Toggle_Window_Tabs_Bar.rs"]
pub mod Toggle_Window_Tabs_Bar;

#[path = "Native_Host/Trigger_Paste.rs"]
pub mod Trigger_Paste;

#[path = "Native_Host/Uninstall_Shell_Command.rs"]
pub mod Uninstall_Shell_Command;

#[path = "Native_Host/Unmaximize_Window.rs"]
pub mod Unmaximize_Window;

#[path = "Native_Host/Update_Touch_Bar.rs"]
pub mod Update_Touch_Bar;

#[path = "Native_Host/Update_Window_Accent_Color.rs"]
pub mod Update_Window_Accent_Color;

#[path = "Native_Host/Update_Window_Controls.rs"]
pub mod Update_Window_Controls;

#[path = "Native_Host/Write_Clipboard_Buffer.rs"]
pub mod Write_Clipboard_Buffer;

#[path = "Native_Host/Write_Clipboard_Find_Text.rs"]
pub mod Write_Clipboard_Find_Text;

#[path = "Native_Host/Write_Clipboard_Text.rs"]
pub mod Write_Clipboard_Text;
