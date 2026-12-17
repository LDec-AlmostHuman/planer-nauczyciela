import adapter from '@sveltejs/adapter-static';
import { vitePreprocess } from '@sveltejs/vite-plugin-svelte';

const OUT = process.env.VITE_STATIC_DEMO === '1' ? 'build-demo' : 'build';

/** Static SPA served by the Rust backend (fallback to index.html for client routing). */
export default {
	preprocess: vitePreprocess(),
	kit: {
		// The static read-only demo (VITE_STATIC_DEMO=1) builds into its own folder.
		adapter: adapter({ pages: OUT, assets: OUT, fallback: 'index.html' }),
		// Optional sub-folder hosting for the static demo, e.g. BASE_PATH=/planer-nauczyciela (no trailing slash).
		paths: { base: process.env.BASE_PATH ?? '' },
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
	}
};
