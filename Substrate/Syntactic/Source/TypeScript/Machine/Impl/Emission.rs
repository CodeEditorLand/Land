//! # Syntactic::TypeScript::Machine::Impl::Emission: render, commit, module and declare methods
//!
//! Router for the emission method children; each child owns its method.

#[path = "Render.rs"]
pub mod Render;

#[path = "Commit.rs"]
pub mod Commit;

#[path = "Module.rs"]
pub mod Module;

#[path = "Module_At.rs"]
pub mod Module_At;

#[path = "Render_Module.rs"]
pub mod Render_Module;

#[path = "Declare.rs"]
pub mod Declare;
