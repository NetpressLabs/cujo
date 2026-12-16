# cujo

[![Rust](https://img.shields.io/badge/Rust-2024_edition-DEA584.svg?logo=rust&logoColor=white)](Cargo.toml)
[![CI](https://github.com/netpresslabs/cujo/actions/workflows/ci.yml/badge.svg)](https://github.com/netpresslabs/cujo/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/netpresslabs/cujo.svg)](https://github.com/netpresslabs/cujo/releases/latest)
[![License](https://img.shields.io/github/license/netpresslabs/cujo.svg)](LICENSE)

Sometimes you just want your scans. The `cujo` command fetches PDF scans from a scan server that shares
them over WebDAV, without opening a browser or a desktop app.

![cujo listing the scans on a scan server](docs/example.png)

The first run asks for the server's address and remembers it. To take the scans off the server:

```
% cujo move
Moving 1797460314.pdf to ~/Downloads/
Moving 1797452567.pdf to ~/Downloads/
```

## Commands

| Command | What it does |
|---|---|
| `cujo` | Lists everything on the server, newest first. |
| `cujo fetch` | Downloads every scan to `~/Downloads/`, skipping scans already there. |
| `cujo move` | Downloads every scan, then deletes it from the server. |
| `cujo delete` | Deletes every scan from the server, after listing them and asking. |
| `cujo help` | Shows the full help. |

| Option | |
|---|---|
| `-s ADDRESS` | Uses a different server, and remembers it from then on. |
| `-o DIR` | Saves scans in `DIR` in place of `~/Downloads/` (`fetch` and `move`). |
| `-y` | Deletes without asking (`delete`). |

## How it behaves

- **The server is remembered.** The first run asks for its address, and `cujo` saves it in
  `~/.config/cujo/server` once the server answers, so a mistyped address is never saved.
- **A scan is a file named like `1797452567.pdf`:** ten digits and `.pdf`, the names the server
  gives emailed scans. Other files on the server are listed but never fetched, moved or deleted.
- **Moving is the safe way to empty the server.** It deletes a scan only after its download is
  complete and the size matches the server's. A partial download is never left behind under the
  scan's own name.
- **Deleting asks first.** In a script, where nobody can answer, `delete` refuses unless you pass
  `-y`.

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
output and [expect-rust](https://crates.io/crates/expect-rust) for matchers. They cover parsing
the arguments, reading the server's `PROPFIND` reply (from a saved copy, in `tests/fixtures/`),
and formatting the listing, without needing a server.

## License

MIT
