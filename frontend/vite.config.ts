import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { vitePreprocess } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';

// 2026-12-17: SvelteKit 3 no longer reads svelte.config.js - its settings moved here unchanged
// (the advisories fixed by the upgrade: GHSA-pfhg-q3qv-9q6r, GHSA-27mw-82g8-phjj and others in
// SvelteKit 2, GHSA-jf9x-2fg2-hx4w in adapter-static 3, GHSA-pxg6-pf52-xh8x in cookie).
const OUT = process.env.VITE_STATIC_DEMO === '1' ? 'build-demo' : 'build';

// In dev the API runs in the portal container; proxy /api to it.
export default defineConfig({
	plugins: [
		/** Static SPA served by the Rust backend (fallback to index.html for client routing). */
		sveltekit({
			preprocess: vitePreprocess(),
			// The static read-only demo (VITE_STATIC_DEMO=1) builds into its own folder.
			adapter: adapter({ pages: OUT, assets: OUT, fallback: 'index.html' }),
			// Optional sub-folder hosting for the static demo, e.g. BASE_PATH=/planer-nauczyciela (no trailing slash).
			paths: { base: (process.env.BASE_PATH ?? '') as '' | `/${string}` },
			// Content-Security-Policy as a <meta> tag with hashes of SvelteKit's inline bootstrap script.
			// frame-ancestors cannot be set in a meta tag - the server sends X-Frame-Options: DENY.
			csp: {
				mode: 'hash',
				directives: {
					'default-src': ['self'],
					// 'wasm-unsafe-eval': Tesseract OCR runs as WebAssembly (Phase 17 rozkład import).
					'script-src': ['self', 'wasm-unsafe-eval'],
					'worker-src': ['self'],
					'style-src': ['self', 'unsafe-inline'],
					'img-src': ['self', 'data:'],
					'font-src': ['self'],
					'connect-src': ['self'],
					'object-src': ['none'],
					'base-uri': ['self'],
					'form-action': ['self']
				}
			}
		})
	],
	server: {
		port: 5191,
		proxy: { '/api': process.env.API_PROXY ?? 'http://192.168.1.10:5190' }
	}
});
