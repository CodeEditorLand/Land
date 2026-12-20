import { fontFamily } from "tailwindcss/defaultTheme";

/** @type {import('tailwindcss').Config} */
export default {

	content: [
		"./Public/**/*.html",

		"./Source/**/*.{astro,css,html,js,json,jsx,md,mdx,scss,svelte,ts,tsx,vue}",

		"./index.html",

		// @ts-ignore
		`${__dirname}/**/*.vue`,

		// @ts-ignore
		`${__dirname}/frontend/**/*.{css,html,ts,js}`,

		// @ts-ignore
		`${__dirname}/src/main.js`,

		// @ts-ignore
		`${__dirname}/src/{components,views}/**/*.js`,
	],

	darkMode: "media",

	plugins: [
		require("@tailwindcss/forms"),

		require("@tailwindcss/typography"),

		require("@tailwindcss/aspect-ratio"),
	],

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
