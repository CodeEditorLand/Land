//! # LibraryStore::Inventory::Mechanism::Planes: the planes a mechanism can belong to

/// The planes a mechanism can belong to.
pub const Const: &[&str] = &[
	crate::Foundation::Vocabulary::Plane::Renderer_Main::Const,
	crate::Foundation::Vocabulary::Plane::Renderer_Ext_Host::Const,
	crate::Foundation::Vocabulary::Plane::Ext_Host_Main::Const,
	crate::Foundation::Vocabulary::Plane::Shared_Process::Const,
	crate::Foundation::Vocabulary::Plane::Sky_Bridge::Const,
	crate::Foundation::Vocabulary::Plane::Tauri::Const,
	crate::Foundation::Vocabulary::Plane::Contribution::Const,
	crate::Foundation::Vocabulary::Plane::Service::Const,
	crate::Foundation::Vocabulary::Plane::Host::Const,
	crate::Foundation::Vocabulary::Plane::Artifact::Const,
	crate::Foundation::Vocabulary::Plane::Proxy::Const,
	crate::Foundation::Vocabulary::Plane::Route::Const,
	crate::Foundation::Vocabulary::Plane::Boundary::Const,
];

use super::*;
