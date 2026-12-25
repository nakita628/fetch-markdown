import { defineConfig } from "vite-plus";

export default defineConfig({
  pack: {
    entry: ["src/bin.ts", "src/config.ts", "src/core.ts", "src/index.ts"],
    // Each file's declarations are written from that file alone, so every export names its type.
    dts: { generator: "oxc" },
    fixedExtension: false,
    platform: "node",
    target: "node22.18",
  },
  test: {
    include: ["test/**/*.test.ts"],
    // The addon is loaded once for all of the files.
    pool: "threads",
  },
});
