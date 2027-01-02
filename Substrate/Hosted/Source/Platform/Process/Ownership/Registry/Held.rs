//! # Hosted::Platform::Process::Ownership::Registry::Held: the process-wide named lease table

/// The process-wide named lease table.
pub(in crate::Platform::Process) static Const: Mutex<
	BBTreeMap<String, super::super::Lease::Struct>,
> = Mutex::new(BBTreeMap::new());

use std::sync::Mutex;

use bbtree::unsync::BBTreeMap;
