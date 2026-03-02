import { wasm } from "rolldown-plugin-wasm";
import { defineConfig } from "tsdown";

export default defineConfig({
  entry: {
    index: "./src/index.ts",
    worker: "./src/worker.ts",
  },
  format: "esm",
  dts: true,
  plugins: [
    wasm({
      maxFileSize: 0, // Always emit .wasm as separate file (it's >200KB)
      targetEnv: "browser",
    }),
  ],
});
