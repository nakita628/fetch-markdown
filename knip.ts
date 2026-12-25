// Knip finds files, exports and dependencies that nothing uses. What is named here is something it
// cannot see for itself.

import type { KnipConfig } from "knip";

export default {
  // Installed by itself: Bazelisk reads .bazelversion.
  ignoreBinaries: ["bazel"],
  workspaces: {
    "npm/fetch-markdown": {
      // Bazel runs the first two, and the tests have fetch-markdown itself read the third.
      entry: ["bench/bench.ts", "test/record.ts", "test/fixtures/*/fetch-markdown.config.ts"],
    },
  },
  // `vp lint` runs the rules that need types with it, and finds it by its name.
  ignoreDependencies: ["oxlint-tsgolint"],
  treatConfigHintsAsErrors: true,
} satisfies KnipConfig;
