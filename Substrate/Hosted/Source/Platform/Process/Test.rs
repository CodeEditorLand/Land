//! # Hosted::Platform::Process::Test: Process unit tests
//!
//! ## Contract
//!
//! - One leaf per test; `Expected_Node` and `Observed_Stale` build the shared
//!   classification fixtures, the Windows helpers build real child trees for
//!   the native tests, and
//!   `Emit_Held_Law_Rows_For_Descendant_Additivity_And_Absence` checks the
//!   descendant additivity and absence law rows.
//!
//! ## Limits
//!
//! - Native tests spawn real short-lived processes; classification, lease and
//!   registry tests are pure or touch only this process.

mod Expected_Node;

mod Observed_Stale;

mod Windows_Script_Command;

mod Windows_Sleep_Command;

mod Wait_Dead;

mod Wait_For_Descendants;

mod Tree_Marker_Script;

mod Classify_Accepts_Only_A_Verified_Older_Owner;

mod Classify_Refuses_Self_And_Unverified_Or_Foreign_Shape;

mod Classify_Folds_Case_Only_When_Requested;

mod Match_Image_By_Basename_Only;

mod Match_Command_Line_Requiring_Every_Non_Empty_Fragment;

mod Decode_Network_Order_Port;

mod Select_Listener_PIDs_Filtering_Port_State_Zero_And_Duplicates;

mod Collect_Descendants_Without_Cycles;

mod Convert_File_Time_To_Epoch_Milliseconds;

mod Refuse_Attach_For_PID_Zero;

mod Hold_Replace_Release_And_Release_All_Registry_Entries;

mod Install_Exit_Hook_Idempotently;

mod Observe_Windows_Image_Command_Line_And_Creation_Time;

mod Kill_Windows_Child_And_Grandchild_On_Owned_Lease_Drop;

mod Terminate_Windows_Tree_Without_A_Job;

mod Verify_Windows_Listener_Identity_Before_Terminating;

mod Emit_Held_Law_Rows_For_Descendant_Additivity_And_Absence;
