import path from "node:path";
import { fileURLToPath } from "node:url";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

const root = path.dirname(fileURLToPath(import.meta.url));

export default defineConfig({
  // Project Pages serves the showcase at /stone-and-light-ui/.
  // Local `vite` keeps a relative base unless the workflow sets VITE_BASE.
  base: process.env.VITE_BASE || "./",
  plugins: [react()],
  resolve: {
    alias: [
      {
        find: "@stone-and-light/react/styles.css",
        replacement: path.resolve(root, "../../packages/react/src/styles.css"),
      },
      {
        find: "@stone-and-light/react",
        replacement: path.resolve(root, "../../packages/react/src/index.ts"),
      },
    ],
  },
  server: {
    host: "0.0.0.0",
    port: 5173,
  },
});
