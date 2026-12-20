import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";

// 6022 is this project's port in dev-ports; Tauri's devUrl points here.
export default defineConfig({
  root: "web",
  plugins: [react(), tailwindcss()],
  resolve: { alias: [{ find: /^@\//, replacement: "/src/" }] },
  clearScreen: false,
  server: { port: 6022, strictPort: true },
  build: { outDir: "../dist", emptyOutDir: true },
});
