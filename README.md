# cujo

[![CI](https://github.com/netpresslabs/cujo/actions/workflows/ci.yml/badge.svg)](https://github.com/netpresslabs/cujo/actions/workflows/ci.yml)
[![License](https://img.shields.io/github/license/netpresslabs/cujo)](LICENSE)

Sometimes you just want your scans. The `cujo` command fetches PDF scans from a scan server that shares
them over WebDAV, without opening a browser or a desktop app.

```
cujo                    # list the scans on the remembered server
cujo fetch              # download every new scan, then quit
cujo clean              # delete the scans already downloaded from the server
cujo list 10.0.1.111    # name a server, which is remembered from then on
```

Only the command line works so far: `cujo` reads the arguments above and prints what it would do.
Listing, fetching and cleaning come next.

## How it behaves

- **The server is remembered.** Name it once and leave it off after that. Running `cujo` with no
  remembered server asks for one.
- **Scans go to the current directory,** like `curl -O`, `wget` and `scp`. Use `-o DIR` to put
  them somewhere else, and `cujo fetch` prints the full path of where they went.
- **Fetching skips scans you already have,** so running it twice does nothing the second time.
- **Cleaning only deletes what's been downloaded.** The `cujo` command keeps a record of what it
  fetched, so `clean` never removes a scan you haven't pulled yet, whichever directory you run it
  from.

## Installing

The plan is Homebrew on macOS and winget on Windows, from binaries attached to each GitHub release.
Until then, build it with Cargo:

```
cargo install --git https://github.com/netpresslabs/cujo
```

## Development

```
make test     # the specs, with nested output
make lint     # cargo fmt --check and clippy
make check    # both, quiet unless something fails
```

The specs use [rsspec](https://crates.io/crates/rsspec) for nested `describe`/`context`/`it`
output and [expect-rust](https://crates.io/crates/expect-rust) for matchers.

## License

MIT
