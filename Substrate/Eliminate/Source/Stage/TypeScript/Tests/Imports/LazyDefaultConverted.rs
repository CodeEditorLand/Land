//! # Eliminate::Stage::TypeScript::Tests::LazyDefaultConverted: Default imports used only in awaitable bodies become awaited dynamic imports and the function becomes async.

#[test]
fn Fn() {
	let Out = Run(concat!(
		"import ResolveChannelEvent from \"./ResolveChannelEvent.js\";\n\n",
		"import SubscribeWire from \"./SubscribeWire.js\";\n\n",
		"export default (Channel: string, Event: string, OnFire: (Payload: unknown) => void, Argument?: unknown): () => void => {\n",
		"\tconst Wire = ResolveChannelEvent(Channel, Event);\n\n",
		"\tif (!Wire) return () => {};\n\n",
		"\treturn SubscribeWire(Wire, OnFire, Argument);\n",
		"};\n",
	))
	.expect("converted");

	assert!(
		Out.contains("export default async ("),
		"got: {Out}"
	);

	assert!(
		Out.contains("): Promise<() => void> => {"),
		"got: {Out}"
	);

	assert!(
		Out.contains("const Wire = (await import(\"./ResolveChannelEvent.js\")).default(Channel, Event);"),
		"got: {Out}"
	);

	assert!(
		Out.contains("return (await import(\"./SubscribeWire.js\")).default(Wire, OnFire, Argument);"),
		"got: {Out}"
	);

	assert!(!Out.contains("import ResolveChannelEvent"), "got: {Out}");

	assert!(!Out.contains("import SubscribeWire"), "got: {Out}");
}

use crate::Stage::TypeScript::{Tests::Support::Run::Fn as Run, *};
