# Fetch Markdown

Get a web page as Markdown, or an [llms.txt](https://llmstxt.org/) as it is. The converter is
written in Rust.

```bash
npx fetch-markdown search https://example.com
```

The [README of the package](./npm/fetch-markdown/README.md) says how to use it.

## Layout

| Path                                                         | What it is                                              |
| ------------------------------------------------------------ | ------------------------------------------------------- |
| [`npm/fetch-markdown`](./npm/fetch-markdown)                 | The npm package: the command and the API, in TypeScript |
| [`npm/fetch-markdown/addon`](./npm/fetch-markdown/addon)     | The converter as an addon for Node.js                   |
| [`shared/rust-fetch-markdown`](./shared/rust-fetch-markdown) | The converter itself, which knows nothing of Node.js    |
| [`platforms`](./platforms)                                   | The eight platforms the addon is built for              |

## Development

On Linux or a Mac, [Bazelisk](https://github.com/bazelbuild/bazelisk) is all it takes. Bazel fetches
Rust, the C toolchain, Node.js and the npm packages by itself, each at the version this repository
names.

```bash
bazel test //...                           # every test, linter and formatter
bazel run //npm/fetch-markdown:bench       # how fast it is
bazel build //npm/fetch-markdown:package   # the npm package, with the addons of all eight platforms
```

An editor also wants [rustup](https://rustup.rs), which reads `rust-toolchain.toml`, `pnpm install`,
and `pnpm dist` for the types that the tests import. With all of that, `pnpm fix` formats everything
and fixes what the linters can.

The lints are in [`Cargo.toml`](./Cargo.toml) for Rust and in [`vite.config.ts`](./vite.config.ts)
for TypeScript. Every one of them is an error.

The whole package is only built on a Mac: Bazel downloads Apple's SDK to link the two addons for
macOS, and Apple licenses that for use on a Mac only. Everything else works on Linux as well.

## Releasing

A pull request that changes what the package does has a [changeset](./.changeset/README.md), and
merging it is a release. The rest is up to [`release.yml`](./.github/workflows/release.yml): it opens
a pull request with the next version, merges that too, publishes the version and writes the release
on GitHub. The file that goes to npm is the one the tests have run against on all eight platforms.

A pull request is tested on Linux only, because a Mac takes up to a quarter of an hour to build the
package for all eight. So what breaks on another platform shows up in the release, which then stops
before npm. Merge a fix, and the same version is tried again.

npm trusts the workflow rather than a token, but only for a package it already has. So version 0.0.0
is published by hand, and everything after it by the workflow:

1. In the settings of the repository, add an environment called `release` that only `main` may
   deploy to, and allow GitHub Actions to create pull requests.
2. Before the first changeset is merged, build the package on a Mac and publish it, and tell npm
   about the workflow, which takes npm 11.15 or later:

   ```bash
   bazel build //npm/fetch-markdown:package
   npm publish ./bazel-bin/npm/fetch-markdown/package
   npm trust github fetch-markdown --repo nakita628/fetch-markdown \
     --file release.yml --env release --allow-publish
   ```

3. Merge that pull request within two days, which publishes version 0.1.0. npm drops a workflow that
   has published nothing by then.

## License

Distributed under the MIT License. See [LICENSE](./LICENSE) for more information.
