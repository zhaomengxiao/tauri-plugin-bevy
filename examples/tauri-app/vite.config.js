import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";

// const host = process.env.TAURI_DEV_HOST;
const host = '127.0.0.1';

// https://vite.dev/config/
export default defineConfig({
  plugins: [svelte()],

  // Vite options tailored for Tauri development and only applied in `tauri dev` or `tauri build`
  // prevent Vite from obscuring rust errors
  clearScreen: false,

  // Fix Vite cache issues with local plugin - force re-optimization
  optimizeDeps: {
    force: true,
  },

  // Tauri expects a fixed port, fail if that port is not available
  server: {
    host: host || false,
    port: 1420,
    strictPort: true,
    hmr: host ? {
      protocol: 'ws',
      host,
      port: 1421
    } : undefined,
    watch: {
      // Watch for changes in the local plugin
      ignored: ['!**/node_modules/tauri-plugin-bevy-api/**'],
    },
  },
})
