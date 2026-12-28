import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

// The render tests (`node --test`) each start a Vite server only to load modules. They run side by side, and what a dev server
// does beside that (bundling the packages ahead into the one node_modules/.vite, watching files, a socket for the browser)
// left one of them waiting for good now and then.
const inTest = !!process.env.NODE_TEST_CONTEXT;

// The Svelte app lives in ui/; Tauri loads ui/dist (see src-tauri/tauri.conf.json).
export default defineConfig({
  root: 'ui',
  plugins: [svelte(inTest ? { prebundleSvelteLibraries: false } : {})],
  clearScreen: false,
  server: { port: 1420, strictPort: true, ...(inTest && { watch: null, ws: false, hmr: false }) },
  ...(inTest && { optimizeDeps: { noDiscovery: true, include: [] } }),
  build: { outDir: 'dist', emptyOutDir: true, target: 'safari15' },
});
