# Developing cujo

## Building and testing

```
make test     # every spec, with nested output
make lint     # cargo fmt --check and clippy
make check    # both, quiet unless something fails
cargo run -q -- help
```

The specs use [rsspec](https://crates.io/crates/rsspec) for nested `describe`/`context`/`it` output and
[expect-rust](https://crates.io/crates/expect-rust) for matchers:

- `tests/args.rs`, `tests/address.rs`, `tests/listing.rs` and `tests/format.rs` test the pure functions,
  including a real `PROPFIND` reply saved in `tests/fixtures/`.
- `tests/end_to_end.rs` runs the built `cujo` binary against a small WebDAV server started inside the
  test, with a temporary home folder, so it never touches your own `~/Downloads` or settings.

CI runs the lint once and the specs on Linux, macOS, Windows x64 and Windows ARM. The two prompts (the
first run's address and `delete`'s y/N) need a real terminal, so check those by hand after changing them.

## Releasing

A release is a tag. The `Release` workflow builds `cujo` for Apple silicon, Intel Macs, Windows x64 and
Windows ARM, checks each native build runs, and attaches the archives and a `SHA256SUMS` file to the
GitHub release. Its last job updates the Homebrew formula in
[NetpressLabs/homebrew-tap](https://github.com/NetpressLabs/homebrew-tap) to the new archives and their
checksums, using a deploy key that can push only to the tap (the `HOMEBREW_TAP_DEPLOY_KEY` secret).

1. Bump `version` in `Cargo.toml` and commit it.
2. Write the release notes in `docs/releases/vX.Y.Z.md` and commit them. The workflow publishes this file
   as the release text, and fails if it's missing.
3. Run `make check`, then tag the commit and push the tag:

   ```
   git tag -a vX.Y.Z -m "cujo X.Y.Z"
   git push origin vX.Y.Z
   ```

The workflow refuses a tag that doesn't match `Cargo.toml`'s version. If the release already exists, it
replaces the archives on it.

To try a build without releasing, run the `Release` workflow from the Actions tab (**Run workflow**). Each
build is then a downloadable artifact on that run's page, such as `cujo-aarch64-pc-windows-msvc` for
Windows on ARM.
