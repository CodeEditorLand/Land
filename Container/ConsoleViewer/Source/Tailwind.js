globalThis.tailwind = globalThis.tailwind || {};

globalThis.tailwind.config = {

	darkMode: "class",

	theme: {
		extend: {
			borderRadius: {
				"DEFAULT": "0px",

				"full": "9999px",

				"lg": "0px",

				"md": "0px",

				"sm": "0px",
			},

			colors: {
				"light-background": "#FFFFFF",

				"light-error": "#A83639",

				"light-error-container": "#FFDAD8",

				"light-ok": "#006C4B",

				"light-ok-container": "#68FCBF",

				"light-on-background": "#161C27",

				"light-on-error": "#FFFFFF",

				"light-on-error-container": "#881D24",

				"light-on-ok": "#FFFFFF",

				"light-on-ok-container": "#002114",

				"light-on-primary": "#FFFFFF",

				"light-on-primary-container": "#FEFCFF",

				"light-on-secondary": "#FFFFFF",

				"light-on-secondary-container": "#00714E",

				"light-on-surface": "#161C27",

				"light-on-surface-variant": "#424753",

				"light-on-tertiary": "#FFFFFF",

				"light-on-tertiary-container": "#FFFBFF",

				"light-on-warning": "#FFFFFF",

				"light-on-warning-container": "#261A00",

				"light-outline": "#5A5F6B",

				"light-outline-variant": "#9BA1AE",

				"light-primary": "#0057C2",

				"light-primary-container": "#2C70E2",

				"light-secondary": "#006C4B",

				"light-secondary-container": "#64F9BC",

				"light-surface": "#FFFFFF",

				"light-surface-bright": "#FFFFFF",

				"light-surface-container": "#F1F5F9",

				"light-surface-container-high": "#E2E8F0",

				"light-surface-container-highest": "#CBD5E1",

				"light-surface-container-low": "#F8FAFC",

				"light-surface-container-lowest": "#FFFFFF",

				"light-surface-dim": "#E2E8F0",

				"light-surface-variant": "#F1F5F9",

				"light-tertiary": "#8C4B00",

				"light-tertiary-container": "#B06000",

				"light-warning": "#795900",

				"light-warning-container": "#FFDF9F",
			},

			fontFamily: {
				"body": ['"Instrument Sans"', "sans-serif"],

				"headline": ['"Afacad Flux"', "sans-serif"],

				"label": ['"Instrument Sans"', "sans-serif"],

				"mono": ['"Source Code Pro"', "monospace"],

				"title": ['"Instrument Sans"', "sans-serif"],
			},

			fontSize: {
				"body-md": [
					"13px",

					{
						fontWeight: "400",

						letterSpacing: "0px",

						lineHeight: "18px",
					},
				],

				"headline-lg": [
					"24px",

					{
						fontWeight: "600",

						letterSpacing: "-0.25px",

						lineHeight: "30px",
					},
				],

				"headline-md": [
					"18px",

					{
						fontWeight: "600",

						letterSpacing: "0px",

						lineHeight: "24px",
					},
				],

				"label-md": [
					"12px",

					{
						fontWeight: "500",

						letterSpacing: "0.1px",

						lineHeight: "16px",
					},
				],

				"label-sm": [
					"11px",

					{
						fontWeight: "500",

						letterSpacing: "0.2px",

						lineHeight: "14px",
					},
				],

				"mono-md": [
					"13px",

					{
						fontWeight: "400",

						letterSpacing: "0px",

						lineHeight: "18px",
					},
				],

				"mono-sm": [
					"11px",

					{
						fontWeight: "500",

						letterSpacing: "0px",

						lineHeight: "16px",
					},
				],

				"title-md": [
					"14px",

					{
						fontWeight: "600",

						letterSpacing: "0px",

						lineHeight: "20px",
					},
				],
			},

			spacing: {
				"gutter-lg": "16px",

				"gutter-md": "12px",

				"gutter-sm": "8px",

				"gutter-xl": "24px",

				"gutter-xs": "4px",

				"page-margin": "16px",

				"section": "24px",
			},

			transitionDelay: {
				"state-change": "0ms",

				"surface-enter": "0ms",
			},

			transitionDuration: {
				"state-change": "100ms",

				"surface-enter": "150ms",
			},

			transitionTimingFunction: {
				"state-change": "ease-out",

				"surface-enter": "cubic-bezier(0.2, 0, 0, 1)",
			},
		},
	},
};

if (typeof module !== "undefined") module.exports = globalThis.tailwind.config;
