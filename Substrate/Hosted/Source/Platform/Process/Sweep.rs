//! # Hosted::Platform::Process::Sweep: listener discovery, TCP port decoding and verified stale-owner sweep
//!
//! ## Contract
//!
//! - `Listener_PIDs::Fn(Port) -> Vec<u32>`: listening TCP sockets on `Port` and
//!   their owning PIDs (Windows `GetExtendedTcpTable` IPv4 and IPv6; Linux
//!   `/proc/net/tcp{,6}` + `/proc/<pid>/fd` socket inodes; other Unix platforms
//!   return empty).
//! - `Port_From_Network_Order::Fn` decodes a Windows
//!   `MIB_TCPROW_OWNER_PID.dwLocalPort` network-order value and
//!   `Select_Listener_PIDs::Fn` selects the owning PIDs of LISTEN rows on a
//!   port; `TCP_State_Listen::Const` is the `MIB_TCPROW_OWNER_PID.dwState`
//!   LISTEN value.
//! - `Sweep_Listener::Fn(Port, &Expected, Grace) -> Sweep_Report`: discovers
//!   listeners, observes each, classifies, terminates only `Stale` owners via
//!   `Terminate_Tree`, and reports every candidate with its verdict and whether
//!   termination left it dead. A listener that fails any verification check is
//!   reported and left running: there is no blind port kill.
//! - `Sweep_Candidate::Struct` and `Sweep_Report::Struct` are the typed sweep
//!   rows; `Sweep_Report::Struct.Candidates` is in ascending PID order.
//!
//! ## Limits
//!
//! - IPv6 listeners are discovered on Windows only; Linux `/proc` parsing is
//!   Linux-only and other Unix platforms report no listeners (safe no-op
//!   sweep).
//!
//! Schema index: this file declares its children; `Sweep_Candidate`,
//! `Sweep_Report`, `Sweep_Listener`, `Listener_PIDs`,
//! `Port_From_Network_Order`, `Select_Listener_PIDs` and `TCP_State_Listen`
//! own the listener and sweep stages.

pub mod Listener_PIDs;

pub mod Port_From_Network_Order;

pub mod Select_Listener_PIDs;

pub mod Sweep_Candidate;

pub mod Sweep_Listener;

pub mod Sweep_Report;

pub mod TCP_State_Listen;
