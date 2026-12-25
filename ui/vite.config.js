import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";

// The names do not change: the page is one script, one style and the font.
export default defineConfig({
  plugins: [svelte()],
  build: {
    assetsInlineLimit: 0,
    modulePreload: false,
    rollupOptions: {
      output: { entryFileNames: "app.js", assetFileNames: "[name][extname]" },
    },
  },
  // `npm run dev` with a nginr that has `ui` on http://localhost:8080
  server: { proxy: { "/api": "http://localhost:8080" } },
});
