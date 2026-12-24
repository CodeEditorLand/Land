//! # Constructive::Requirement::Requirements_Test::Repository: categorized test leaves
//!
//! Schema index: declares the test leaves under `Repository/`; each leaf owns
//! one test.

#[path = "Repository/no_json_facts.rs"]
pub mod no_json_facts;

#[path = "Repository/no_scripts.rs"]
pub mod no_scripts;

#[path = "Repository/rerun_if_changed_declared.rs"]
pub mod rerun_if_changed_declared;

#[path = "Repository/shared_depends_on_no_element.rs"]
pub mod shared_depends_on_no_element;

#[path = "Repository/no_composition_crate.rs"]
pub mod no_composition_crate;

#[path = "Repository/build_spec_declarations_are_complete_and_unique.rs"]
pub mod build_spec_declarations_are_complete_and_unique;

#[path = "Repository/the_build_requirements_projection_is_current.rs"]
pub mod the_build_requirements_projection_is_current;
