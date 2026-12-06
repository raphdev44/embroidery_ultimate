import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// Le frontend est servi par le binaire Rust en mode local ; en développement,
// Vite renvoie les appels /api vers ce même binaire.
export default defineConfig({
  plugins: [react()],
  server: {
    host: "127.0.0.1",
    port: 5173,
    proxy: {
      "/api": {
        target: "http://127.0.0.1:8080",
        changeOrigin: false,
      },
    },
  },
  build: {
    outDir: "dist",
    sourcemap: false,
    // Cible le moteur Chromium embarqué par l'enveloppe desktop : le minifieur
    // conserve alors `backdrop-filter` (verre) au lieu de la seule variante
    // préfixée, que ce moteur n'applique plus.
    target: "chrome120",
    cssTarget: "chrome120",
  },
  test: {
    environment: "node",
    // Les specs Playwright vivent dans e2e/ et ne doivent pas être chargées par
    // Vitest (elles importent @playwright/test et démarrent un serveur).
    include: ["src/**/*.test.ts"],
  },
});
