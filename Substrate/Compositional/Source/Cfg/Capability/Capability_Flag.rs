//! # Cfg::Capability::Capability_Flag: Capability_Flag

use crate::Cfg::Capability::Capability_Name::Fn as Capability_Name;

use crate::Cfg::Capability::Capability_Feature::Fn as Capability_Feature;

/// The cfg flag of a capability name (`Window` -> `land_cap_window`).
pub fn Fn(Name:&str) -> String {
	Capability_Name(&Capability_Feature(Name))
}
