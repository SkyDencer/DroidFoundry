import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// Tauri expects a fixed dev port and no auto-open in dev mode.
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
  },
  envPrefix: ["VITE_", "TAURI_ENV_"],
  build: {
    // Tauri builds are served from a local file:// origin, so relative
    // asset paths are required.
    rollupOptions: {
      output: {
        assetFileNames: (asset) =>
          asset.name && asset.name.endsWith(".html") ? asset.name : "assets/" + asset.name,
      },
    },
    // Tauri can't serve dynamic imports of node_modules by default.
    splitChunks: false,
  },
});
