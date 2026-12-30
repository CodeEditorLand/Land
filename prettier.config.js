/** @type {import('prettier').Config} */

export default {

	// =========================================================================
	// Core Formatting Options
	// =========================================================================
	// Always include parens for arrow functions: (x) => x.
	arrowParens: "always",

	// Organize Attributes plugin: group attributes by regex, case-sensitive,
	// sorted A-Z. `$DEFAULT` catches everything not matched by a group.
	attributeGroups: ["$DEFAULT", "^data-"],

	attributeIgnoreCase: false,

	attributeSort: "ASC",

	// Put `>` on the same line as the last attribute in JSX/HTML.
	bracketSameLine: true,

	// Print spaces between brackets in object literals: { foo: bar }.
	bracketSpacing: true,

	// Auto-format embedded code blocks (like in Markdown).
	embeddedLanguageFormatting: "auto",

	// Line endings: Linux/macOS style (LF).
	endOfLine: "lf",

	// CSS-style whitespace handling in HTML (respects display: inline).
	htmlWhitespaceSensitivity: "css",

	// =========================================================================
	// Plugin: Sort Imports (@ianvs/prettier-plugin-sort-imports)
	// =========================================================================
	// Define the order of imports. Empty strings create blank lines.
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

	// Parser plugins to enable for import sorting analysis.
	importOrderParserPlugins: ["typescript", "jsx", "decorators-legacy"],

	// TypeScript version the import sorter targets.
	importOrderTypeScriptVersion: "5.5.4",

	// Use double quotes in JSX attributes.
	jsxSingleQuote: false,

	// =========================================================================
	// File Overrides
	// =========================================================================
	overrides: [
		// JavaScript / JSX
		{
			files: "*.{js,mjs,cjs,jsx}",

			options: {
				parser: "oxc",
			},
		},

		// TypeScript / TSX
		{
			files: "*.{ts,mts,cts,tsx}",

			options: {
				// OXC parser: accepts the tree the Babel/TS parsers reject and
				// matches the Land toolchain (oxlint/oxc).
				parser: "oxc-ts",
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

	// =========================================================================
	// Plugins
	// =========================================================================
	plugins: [
		"@prettier/plugin-oxc",

		"@ianvs/prettier-plugin-sort-imports",

		"prettier-plugin-astro",

		"prettier-plugin-organize-attributes",

		"prettier-plugin-packagejson",

		// package.json field ordering, alongside packagejson above.
		"prettier-plugin-pkg",

		// Shell scripts are owned by shfmt (`Maintain Format --Only shell`),
		// not by Prettier: the two disagree on redirection spacing and would
		// fight. *.sh / *.bash are listed in .prettierignore for the same
		// reason.

		// Svelte components (the override below selects the parser).
		"prettier-plugin-svelte",

		// SQL inside template literals.
		"prettier-plugin-sql",

		// TOML support
		"prettier-plugin-toml",

		// MUST BE LAST
		"prettier-plugin-tailwindcss",
	],

	// Max line length before wrapping.
	printWidth: 80,

	// Wrap markdown text as-is/always since some renderers require it.
	proseWrap: "always",

	// Quote properties in objects only when necessary.
	quoteProps: "preserve",

	// Always use semicolons at end of statements.
	semi: true,

	// Use double quotes instead of single quotes.
	singleQuote: false,

	// Number of spaces per tab (visual width).
	tabWidth: 4,

	// Trailing commas wherever valid (ES5+). Helps git diffs.
	trailingComma: "all",

	// Use tabs for indentation (accessibility friendly).
	useTabs: true,

	// Indent the script and style blocks of Vue single-file components.
	vueIndentScriptAndStyle: true,
};
