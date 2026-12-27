/**
 * # Script/Validate/lib/Property: deterministic seeded generators
 *
 * No external dependencies. Every generator takes an explicit `Random`
 * function so failures reproduce from the seed printed by the test.
 */

/**
 * Mulberry32 PRNG returning floats in [0, 1).
 *
 * @param {number} Seed 32-bit unsigned integer.
 * @returns {() => number}
 */
export function Mulberry32(Seed) {
	let State = Seed >>> 0;

	return () => {
		State = (State + 0x6d2b79f5) >>> 0;
		let Value = State;

		Value = Math.imul(Value ^ (Value >>> 15), Value | 1);
		Value ^= Value + Math.imul(Value ^ (Value >>> 7), Value | 61);

		return ((Value ^ (Value >>> 14)) >>> 0) / 4294967296;
	};
}

/** Integer in [Min, Max] inclusive. */
export function RandomInt(Random, Min, Max) {
	return Min + Math.floor(Random() * (Max - Min + 1));
}

/** Pick one item from a non-empty array. */
export function Pick(Random, Items) {
	return Items[RandomInt(Random, 0, Items.length - 1)];
}

/** Shuffle a copy of `Items` with Fisher-Yates. */
export function Shuffle(Random, Items) {
	const Copy = [...Items];

	for (let Index = Copy.length - 1; Index > 0; Index--) {
		const Swap = RandomInt(Random, 0, Index);

		[Copy[Index], Copy[Swap]] = [Copy[Swap], Copy[Index]];
	}

	return Copy;
}

/** Random ASCII word of `Length` characters from `Alphabet`. */
export function RandomWord(Random, Length, Alphabet = "abcdefghijklmnopqrstuvwxyz") {
	let Out = "";

	for (let Index = 0; Index < Length; Index++) {
		Out += Alphabet[RandomInt(Random, 0, Alphabet.length - 1)];
	}

	return Out;
}

/**
 * Random string that stresses TOML string escaping: quotes, backslashes,
 * newlines, tabs, `#`, brackets and non-ASCII characters.
 */
export function RandomTrickyString(Random) {
	const Pieces = [
		"plain",
		"with space",
		"hash # inside",
		"bracket [ and ]",
		"quote \" inside",
		"single ' inside",
		"backslash \\ inside",
		"line\nbreak",
		"tab\there",
		"unicode é ☃",
		"",
	];
	let Out = "";

	const Count = RandomInt(Random, 1, 4);

	for (let Index = 0; Index < Count; Index++) {
		Out += Pick(Random, Pieces);
	}

	return Out;
}
