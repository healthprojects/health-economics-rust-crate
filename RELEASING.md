# Release process

1. Confirm the worktree is clean and the intended commit is on `main`.
2. Update `CHANGELOG.md`, `Cargo.toml`, `Cargo.lock`, `llms.json`, and
   `CITATION.cff` for the release version, confirming that the version,
   release date, changelog heading, and CFF 1.2 metadata all agree.
3. Run `bin/ci`, `bin/test-coverage`, and `bin/make-ci-minimum-supported-rust-version`.
4. Commit the release changes on `main` so the candidate commit is clean.
5. From the clean candidate commit, run `cargo package --locked`, inspect the
   packaged file list, unpack the archive, and verify that `CITATION.cff` is
   present and every relative license link in `LICENSE.md` resolves to its
   packaged `LICENSES/*/index.md` target.
6. Create an annotated `vX.Y.Z` tag on the verified commit.
7. Publish with `cargo publish --locked` only from the reviewed tag.
8. Push the commit and tag, create GitHub release notes from the changelog, and
   verify docs.rs and crates.io metadata.
9. Add the next `[Unreleased]` comparison link if the release changed it.

Publishing and pushing are external, irreversible actions and require explicit
maintainer authorization.
