//! # LibraryStore::Inventory::Mechanism::Planes

/// The planes a mechanism can belong to.
pub const Const:&[&str] = &[
	crate::Foundation::Vocabulary::Plane::Renderer_Main,

	crate::Foundation::Vocabulary::Plane::Renderer_Ext_Host,

	crate::Foundation::Vocabulary::Plane::Ext_Host_Main,

	crate::Foundation::Vocabulary::Plane::Shared_Process,

	crate::Foundation::Vocabulary::Plane::Sky_Bridge,

	crate::Foundation::Vocabulary::Plane::Tauri,

	crate::Foundation::Vocabulary::Plane::Contribution,

	crate::Foundation::Vocabulary::Plane::Service,

	crate::Foundation::Vocabulary::Plane::Host,

	crate::Foundation::Vocabulary::Plane::Artifact,

	crate::Foundation::Vocabulary::Plane::Proxy,

	crate::Foundation::Vocabulary::Plane::Route,

	crate::Foundation::Vocabulary::Plane::Boundary,
];

use super::*;
