//! Expand the authored source tree into $OUT_DIR/Factory before compiling.

fn main() {
	Factory::Build::Fn(
		concat!(env!("CARGO_MANIFEST_DIR"), "/Source"),
		&std::env::var("OUT_DIR").expect("OUT_DIR"),
		&["Library.rs", "Bin.rs"],
	)
	.expect("Factory expansion");
}
