//! # Hosted::Test::Behavior::URL::Build_Reference_Emits_Authority_Slashes_Only_When_Required: build reference emits authority slashes only when required

#[test]
fn Fn() {
	assert_eq!(
		Build_Reference("file", "", "/a b", "q=1", "frag"),
		"file:///a b?q=1#frag"
	);

	assert_eq!(
		Build_Reference("untitled", "", "Untitled-1", "", ""),
		"untitled:Untitled-1"
	);

	assert_eq!(
		Build_Reference("https", "example.test", "/x", "", ""),
		"https://example.test/x"
	);

	assert_eq!(
		Build_Reference("vscode-remote", "ssh-remote+host", "/srv", "", ""),
		"vscode-remote://ssh-remote+host/srv"
	);
}

use Hosted::URL::Build_Reference::Fn as Build_Reference;
