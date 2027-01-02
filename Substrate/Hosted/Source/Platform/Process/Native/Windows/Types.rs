//! # Hosted::Platform::Process::Native::Windows::Types: Windows SDK #[repr(C)] layouts for job, process and TCP-table calls
//!
//! Schema index: this file declares one leaf per Windows SDK layout; each child
//! owns one `Struct`.

pub mod Job_Basic_Limit_Information;

pub mod Job_IO_Counters;

pub mod Job_CPU_Rate_Control_Information;

pub mod Job_Extended_Limit_Information;

pub mod File_Time;

pub mod Unicode_String;

pub mod Process_Entry;
