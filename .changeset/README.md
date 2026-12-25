# Changesets

A changeset is a Markdown file in this directory that says how far a pull request moves the version
of `fetch-markdown` (`patch`, `minor` or `major`), and the line that goes into its `CHANGELOG.md`.
Add one with `pnpm changeset` in every pull request that changes what the package does; a change to
tests, docs or tooling needs none.

```md
---
"fetch-markdown": patch
---

Keep the title of an image that has no address.
```

Write it for someone who reads the changelog: what is different for them, in one or two sentences.
While the package is at `0.x`, a breaking change is a `minor`.

After a merge to `main`, [release.yml](../.github/workflows/release.yml) opens a pull request called
`chore: version packages`, which applies every changeset there is: it moves the version, writes the
changelog and deletes the files. Then it merges that pull request and publishes the version, without
asking anyone. Never edit the `version` or the `CHANGELOG.md` by hand.

The Rust crates are not published, and their version stays where it is.
