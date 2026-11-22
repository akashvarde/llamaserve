import tailwindcss from '@tailwindcss/vite';
import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

// Tauri serves the frontend from static files, so SvelteKit runs as an SPA:
// adapter-static + fallback page (https://v2.tauri.app/start/frontend/sveltekit/).
// TAURI_DEV_HOST is only set when developing on a mobile device.
const host = process.env.TAURI_DEV_HOST;

export default defineConfig({
	plugins: [
		tailwindcss(),
		sveltekit({
			compilerOptions: {
				// Force runes mode for the project, except for libraries. Can be removed in svelte 6.
				runes: ({ filename }) =>
					filename.split(/[/\\]/).includes('node_modules') ? undefined : true
			},
			adapter: adapter({ fallback: 'index.html' })
		})
	],

	// Tauri dev-server settings (https://v2.tauri.app/start/frontend/vite/)
	clearScreen: false, // keep Rust errors visible
	server: {
		port: 5173, // must match devUrl in src-tauri/tauri.conf.json
		strictPort: true,
		host: host || false,
		hmr: host ? { protocol: 'ws', host, port: 5174 } : undefined,
		watch: { ignored: ['**/src-tauri/**'] }
	}
});
