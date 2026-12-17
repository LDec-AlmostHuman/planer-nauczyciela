import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

// In dev the API runs in the portal container; proxy /api to it.
export default defineConfig({
	plugins: [sveltekit()],
	server: {
		port: 5191,
		proxy: { '/api': process.env.API_PROXY ?? 'http://192.168.1.10:5190' }
	}
});
