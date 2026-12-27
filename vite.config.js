import process from 'node:process'
import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import vuetify from 'vite-plugin-vuetify'

const host = process.env.TAURI_DEV_HOST

export default defineConfig({
  plugins: [vue(), vuetify({ autoImport: true })],
  // Keep Rust's errors on screen.
  clearScreen: false,
  // Prepare these up front. Vite would otherwise find them only once a page
  // is open, and reload it partway through something.
  optimizeDeps: { include: ['fflate', 'vuetify/components/*'] },
  server: {
    // Tauri expects this exact port.
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host ? { protocol: 'ws', host, port: 1421 } : undefined,
    watch: { ignored: ['**/src-tauri/**'] },
  },
  build: { chunkSizeWarningLimit: 900 },
})
