//! # Composite::Vocabulary::Catalogue::Lookup::Count: Count

use crate::Vocabulary::Catalogue::Lookup::All_Addresses::Fn as All_Addresses;

/// Number of declared addresses.
pub fn Fn() -> usize { All_Addresses().len() }
