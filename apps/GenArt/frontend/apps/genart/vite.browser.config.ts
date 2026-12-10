import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

export default defineConfig({
  root: resolve(__dirname, "browser"),
  base: "./",
  publicDir: false,
  css: { postcss: { plugins: [] } },
  plugins: [
    react(),
    {
      name: "genart-browser-notices",
      apply: "build",
      generateBundle() {
        for (const fileName of ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "GEN-PROVENANCE.json"]) {
          this.emitFile({
            type: "asset", fileName,
            source: readFileSync(resolve(__dirname, "../..", "..", fileName)),
          });
        }
      },
    },
  ],
  resolve: {
    alias: {
      "@storyteller/common": resolve(
        __dirname,
        "../../libs/common/src/lib/assets/images/index.ts",
      ),
    },
  },
  build: { outDir: resolve(__dirname, "dist-browser"), emptyOutDir: true },
});
