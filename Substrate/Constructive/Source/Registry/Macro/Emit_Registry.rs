//! # Constructive::Registry::Macro::Emit_Registry: declare one registry writer

/// Declare an `Emit_<Family>_Registry` writer: read `$Family` rows from the
/// store, render them with `$Render`, and write `$File` into `Dir` (or
/// `OUT_DIR`). The store is watched so a changed `Knowledge.redb` re-runs the
/// build script.
macro_rules! Emit_Registry {

	($Name:ident, $Family:ident $(:: $Family_Sub:ident)*, $Render:ident $(:: $Render_Sub:ident)*, $File:literal) => {
		pub fn $Name(
			Directives:&mut Compositional::Build::Build::BuildBuild,

			Knowledge:&std::path::Path,

			Dir:Option<&std::path::Path>,
		) -> Result<(), String> {
			Directives.Watch_Existing(&Knowledge.to_string_lossy());

			let Rows = if Knowledge.is_file() {
				Store::$Family $(:: $Family_Sub)*::Read(Knowledge)?
			} else {
				Vec::new()
			};

			let Text =
				Store::Build::Emit::$Render $(:: $Render_Sub)*(&Rows)?;

			$crate::Registry::Output::Write::Fn($File, &Text, Dir)?;

			Ok(())
		}
	};
}
