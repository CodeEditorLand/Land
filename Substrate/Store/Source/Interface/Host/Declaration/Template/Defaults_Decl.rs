//! # LibraryStore::Interface::Host::Declaration::Template::Defaults_Decl

/// The stored templates: the active Tauri IPC template (whose `Invoke` port is
/// the bridge-installed host seam) and a Mock overload of the same ports.
pub(super) fn Fn() -> Vec<Type> {

	let Ports = vec![
		String::from("Invoke"),

		String::from("OpenWindow"),

		String::from("ReadFile"),

		String::from("WriteFile"),

		String::from("ShowDialog"),

		String::from("Clipboard"),

		String::from("Emit"),

		String::from("Listen"),

		String::from("Path"),

		String::from("Env"),

		String::from("Exit"),
	];

	let Tauri = {
		let mut Each = Type {
			Bindings:vec![
				String::from("Invoke=globalThis.__LAND_HOST__?.Invoke"),

				String::from("OpenWindow=globalThis.__TAURI__?.webviewWindow"),

				String::from("ReadFile=globalThis.__TAURI__?.fs?.readTextFile"),

				String::from(
					"WriteFile=globalThis.__TAURI__?.fs?.writeTextFile",
				),

				String::from("ShowDialog=globalThis.__TAURI__?.dialog?.open"),

				String::from(
					"Clipboard=globalThis.__TAURI__?.clipboardManager?.\
					 writeText",
				),

				String::from("Emit=globalThis.__TAURI__?.event?.emit"),

				String::from("Listen=globalThis.__TAURI__?.event?.listen"),

				String::from("Path=globalThis.__TAURI__?.path"),

				String::from("Env=globalThis.__TAURI__?.env"),

				String::from("Exit=globalThis.__TAURI__?.process?.exit"),
			],

			Contract:String::from("IPC"),

			Digest:String::new(),

			Host:String::from("Tauri"),

			ID:ID_Of::Fn("Tauri", "IPC"),

			Implementation:String::from(
				"Store::Interface::Host::Declaration::Template::Defaults",
			),

			Ports:Ports.clone(),

			State:String::from("Active"),
		};

		Each.Digest = Digest_For::Fn(&Each);

		Each
	};

	let Mock = Overload::Fn(
		&Tauri,

		"Mock",

		&[
			String::from("Invoke=globalThis.__LandMockInvoke__"),

			String::from("OpenWindow=globalThis.__LandMockOpenWindow__"),

			String::from("ReadFile=globalThis.__LandMockReadFile__"),

			String::from("WriteFile=globalThis.__LandMockWriteFile__"),

			String::from("ShowDialog=globalThis.__LandMockShowDialog__"),

			String::from("Clipboard=globalThis.__LandMockClipboard__"),

			String::from("Emit=globalThis.__LandMockEmit__"),

			String::from("Listen=globalThis.__LandMockListen__"),

			String::from("Path=globalThis.__LandMockPath__"),

			String::from("Env=globalThis.__LandMockEnv__"),

			String::from("Exit=globalThis.__LandMockExit__"),
		],

		"Store::Interface::Host::Declaration::Template::Mock",
	);

	vec![Tauri, Mock]
}

use super::*;
