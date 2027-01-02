//! # Hosted::Platform::Process::Native::Windows::Constants: Windows SDK constants for job, process, snapshot and TCP-table calls
//!
//! Schema index: this file declares one leaf per Windows SDK constant; each
//! child owns one `Const`.

pub mod PROCESS_COMMAND_LINE_INFORMATION;

pub mod STATUS_INFO_LENGTH_MISMATCH;

pub mod STATUS_BUFFER_TOO_SMALL;

pub mod JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;

pub mod JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION;

pub mod JOB_OBJECT_LIMIT_JOB_MEMORY;

pub mod JOB_OBJECT_LIMIT_PROCESS_MEMORY;

pub mod JOB_OBJECT_CPU_RATE_CONTROL_ENABLE;

pub mod JOB_OBJECT_CPU_RATE_CONTROL_HARD_CAP;

pub mod JOB_OBJECT_CPU_RATE_CONTROL_INFORMATION_CLASS;

pub mod JOB_OBJECT_EXTENDED_LIMIT_INFORMATION_CLASS;

pub mod PROCESS_SET_QUOTA;

pub mod PROCESS_TERMINATE;

pub mod PROCESS_QUERY_LIMITED_INFORMATION;

pub mod SYNCHRONIZE;

pub mod TH32CS_SNAPPROCESS;

pub mod ERROR_INSUFFICIENT_BUFFER;

pub mod ERROR_ACCESS_DENIED;

pub mod WAIT_TIMEOUT;

pub mod AF_INET;

pub mod AF_INET6;

pub mod TCP_TABLE_OWNER_PID_LISTENER;
