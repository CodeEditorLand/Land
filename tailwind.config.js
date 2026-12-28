import aspectRatio from "@tailwindcss/aspect-ratio";

import forms from "@tailwindcss/forms";

import typography from "@tailwindcss/typography";

import defaultTheme from "tailwindcss/defaultTheme";

const { fontFamily } = defaultTheme;

// This file is an ES module (`"type": "module"` in the root manifest), so
// `__dirname` and `require` are not defined. `import.meta.dirname` is the
// ESM spelling of the config directory.
const Root = import.meta.dirname;

/** @type {import('tailwindcss').Config} */
export default {

	content: [
		"./Public/**/*.html",

		"./Source/**/*.{astro,css,html,js,json,jsx,md,mdx,scss,svelte,ts,tsx,vue}",

		"./index.html",

		`${Root}/**/*.vue`,

		`${Root}/frontend/**/*.{css,html,ts,js}`,

		`${Root}/src/main.js`,

		`${Root}/src/{components,views}/**/*.js`,
	],

	darkMode: "media",

	plugins: [forms, typography, aspectRatio],

	theme: {
		container: {
			center: true,
		},

		extend: {
			colors: {
				backgroundDark: "var(--background-dark)",

				backgroundLight: "var(--background-light)",
			},

			fontFamily: {
				sans: ["Fira Sans", "Albert Sans", ...fontFamily.sans],
			},

			ringWidth: {
				2: "2.1px",
			},

			transitionTimingFunction: {
				Ease: "cubic-bezier(0.21, 0.1, 0.21, 1)",
			},

			typography: {
				DEFAULT: {
					css: {
						a: {
							"font-weight": "400",
						},
					},
				},
			},
		},
	},
};
