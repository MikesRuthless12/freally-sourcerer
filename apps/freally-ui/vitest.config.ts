import { defineConfig } from "vitest/config";
import { svelte, vitePreprocess } from "@sveltejs/vite-plugin-svelte";

export default defineConfig({
  plugins: [
    svelte({
      hot: false,
      // ⚠ Not `svelte.config.js` here: its `vitePreprocess()` runs a
      // component's `<style>` through `preprocessCSS` from Vite 6, the app's
      // Vite, while vitest 2 runs on its own Vite 5, and the two cannot share
      // a config ("Cannot create proxy with a non-object as target or
      // handler" for the first component a test renders). A unit test reads
      // no CSS, so the styles are left to the Svelte compiler as written;
      // the rest is the config file's.
      configFile: false,
      preprocess: vitePreprocess({ style: false }),
      compilerOptions: { runes: true }
    })
  ],
  test: {
    environment: "jsdom",
    include: ["tests/unit/**/*.test.ts"],
    globals: false,
    setupFiles: ["./tests/setup.ts"]
  },
  resolve: {
    conditions: ["browser"],
    dedupe: ["@tauri-apps/api"]
  }
});
