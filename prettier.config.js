/** @type {import('prettier').Config} */
export default {
	// =========================================================================
	// Core Formatting Options
	// =========================================================================
	// Max line length before wrapping. 80 is standard for readability.
	arrowParens: "always",

	// Use tabs for indentation (accessibility friendly).
	attributeGroups: ["$DEFAULT", "^data-"],

	// Number of spaces per tab (visual width).
	attributeIgnoreCase: false,

	// Always use semicolons at end of statements.
	attributeSort: "ASC",

	// Use double quotes instead of single quotes.
	bracketSameLine: true,

	// Trailing commas wherever valid (ES5+). Helps git diffs.
	bracketSpacing: true,

	// Put > on the same line as the last attribute in JSX/HTML.
	embeddedLanguageFormatting: "auto",

	// Print spaces between brackets in object literals. { foo: bar }
	endOfLine: "lf",

	// Always include parens for arrow functions. (x) => x
	htmlWhitespaceSensitivity: "css",

	// Line endings: Linux/macOS style (LF).
	importOrder: [
		// Core aliases
		"^@core/(.*)$",

		"",

		// Server aliases
		"^@server/(.*)$",

		"",

		// UI aliases
		"^@ui/(.*)$",

		"",

		// Everything not matched above
		"<THIRD_PARTY_MODULES>",

		"",

		// Relative imports
		"^[./]",
	],

	// Wrap markdown text as-is/always since some renderers require it.
	importOrderParserPlugins: ["typescript", "jsx", "decorators-legacy"],

	// Quote properties in objects only when necessary.
	importOrderTypeScriptVersion: "5.5.4",

	// =========================================================================
	// HTML / JSX Specifics
	// =========================================================================
	// CSS-style whitespace handling in HTML (respects display: inline).
	jsxSingleQuote: false,

	// Use double quotes in JSX attributes.
	overrides: [
		// JavaScript / JSX
		{
			files: "*.{js,mjs,cjs,jsx}",

			options: {
				parser: "babel",
			},
		},

		// TypeScript / TSX
		{
			files: "*.{ts,mts,cts,tsx}",

			options: {
				// `typescript`, not `babel-ts`: Babel's TS parser rejects valid
				// TypeScript (it fails on Handler.ts:1929), while Prettier's
				// own TypeScript parser accepts the tree and is the default
				// for .ts anyway.
				parser: "typescript",
			},
		},

		// Astro
		{
			files: "*.astro",

			options: {
				parser: "astro",
			},
		},

		// Svelte
		{
			files: "*.svelte",

			options: {
				parser: "svelte",
			},
		},

		// Lua (requires plugin, though not strictly standard prettier)
		{
			files: "*.lua",

			options: {
				parser: "lua",
			},
		},

		// TOML
		{
			files: "*.toml",

			options: {
				parser: "toml",
			},
		},

		// Markdown
		{
			files: "*.md",

			options: {
				parser: "markdown",
			},
		},

		// ---------------------------------------------------------------------
		// JSON Configuration
		// ---------------------------------------------------------------------
		// 1. package.json: STRICT JSON.
		// Must use "json-stringify" to forbid trailing commas/comments which break npm/node.
		{
			files: "package.json",

			options: {
				parser: "json-stringify",

				trailingComma: "none",
			},
		},

		// 2. Other JSONs (VS Code settings, tsconfig, etc.): LOOSE JSON.
		// Allows comments and trailing commas (JSONC).
		{
			excludeFiles: ["package.json"],

			files: "*.json",

			options: {
				// Prettier's 'json' parser allows comments by default
				parser: "json",

				// Optional: keep JSON standard compliant
				trailingComma: "none",
			},
		},
	],

	// Indent script and style tags in Vue files.
	plugins: [
		"@ianvs/prettier-plugin-sort-imports",

		"prettier-plugin-astro",

		"prettier-plugin-organize-attributes",

		"prettier-plugin-packagejson",

		// package.json field ordering, alongside packagejson above.
		"prettier-plugin-pkg",

		// Shell scripts are owned by shfmt (`dum Format shell`), not by
		// Prettier: the two disagree on redirection spacing and would fight.
		// *.sh / *.bash are listed in .prettierignore for the same reason.

		// Svelte components (the override below selects the parser).
		"prettier-plugin-svelte",

		// SQL inside template literals.
		"prettier-plugin-sql",

		// TOML support
		"prettier-plugin-toml",

		// MUST BE LAST
		"prettier-plugin-tailwindcss",
	],

	// Auto-format embedded code blocks (like in Markdown).
	printWidth: 80,

	// =========================================================================
	// Plugins
	// =========================================================================
	// Note: 'prettier-plugin-tailwindcss' MUST be loaded last to work
	// correctly with other plugins.
	proseWrap: "always",

	// =========================================================================
	// Plugin: Organize Attributes
	// =========================================================================
	// Sort attributes alphabetically? "ASC" (A-Z) or false (disabled).
	quoteProps: "preserve",

	// Case sensitivity for attribute sorting.
	semi: true,

	// Group attributes using Regex. '$DEFAULT' catches everything else.
	singleQuote: false,

	// =========================================================================
	// Plugin: Sort Imports (@ianvs/prettier-plugin-sort-imports)
	// =========================================================================
	// Define the order of imports. Empty strings create blank lines.
	tabWidth: 4,

	// parser plugins to enable for import sorting analysis.
	trailingComma: "all",

	useTabs: true,

	// =========================================================================
	// File Overrides
	// =========================================================================
	// Note: tailwindConfig is only applied to files that use Tailwind CSS classes
	vueIndentScriptAndStyle: true,
};
