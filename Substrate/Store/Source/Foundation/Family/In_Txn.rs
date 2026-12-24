//! # LibraryStore::Foundation::Family::In_Txn

use super::*;

/// Whether the current thread is inside an active store transaction.
pub fn Fn() -> bool { Active.with(|Cell| Cell.borrow().is_some()) }
