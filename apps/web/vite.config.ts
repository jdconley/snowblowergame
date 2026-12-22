import { defineConfig } from "vite";

const server = process.env.SNOWBLOWER_SERVER ?? "http://localhost:8787";

export default defineConfig({
  build: {
    outDir: "../../crates/server/public",
    emptyOutDir: true,
    target: "es2022",
    assetsInlineLimit: 0,
    // Served without the .html: /privacy and /support.
    rollupOptions: { input: ["index.html", "privacy.html", "support.html"] },
  },
  server: { port: 4173, strictPort: true, proxy: { "/ws": { target: server, ws: true } } },
});
