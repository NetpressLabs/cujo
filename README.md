# Cujo scan retriever

[![Rust](https://img.shields.io/badge/Rust-2024_edition-DEA584.svg?logo=rust&logoColor=white)](Cargo.toml)
[![CI](https://github.com/netpresslabs/cujo/actions/workflows/ci.yml/badge.svg)](https://github.com/netpresslabs/cujo/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/netpresslabs/cujo.svg)](https://github.com/netpresslabs/cujo/releases/latest)
[![License](https://img.shields.io/github/license/netpresslabs/cujo.svg)](LICENSE)

The [lambada scan server](https://github.com/woodie/lambada) serves the
scans from an old scanner (one that needs an open relay) over WebDAV, so a
web browser, Finder, File Explorer and other WebDAV apps can all reach them.
Each comes with extra steps, though: browsers warn about every download over
plain HTTP, and mounting the folder means connect-as-guest dialogs and
remembering to disconnect.

<img align="left" width="128" src="docs/art_smaller.png">

Fear not, now we have the Cujo scan retriever for the command line:
the quickest way to grab your scans when you're already in a terminal. 
Your time valuable and you want your scans right away. Fortunately,
Cujo doesn't mess around. Set it up once with your scan server's address, 
and from then on a bare `cujo` lists your scans, and `cujo move` brings
them all home to `~/Downloads/` and clears them off the server, 
with no warnings or dialogs to click through. 
<br clear="all">

On the first run, `cujo` asks for a hostname or IP address (e.g.
`10.0.1.111`) and remembers it once the server answers, so a mistyped
address is never saved. Each scan is listed with its size and age.

<img src="docs/example.png" width="608" height="258">

To take the scans off the server:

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

- **A scan is a file named like `1797452567.pdf`:** ten digits and `.pdf`, the names the server
  gives emailed scans. Other files on the server are listed but never fetched, moved or deleted.
- **Moving is the safe way to empty the server.** It deletes a scan only after its download is
  complete and the size matches the server's. A partial download is never left behind under the
  scan's own name.
- **Deleting asks first.** In a script, where nobody can answer, `delete` refuses unless you pass
  `-y`.

## Compatibility

The `cujo` command works with any WebDAV folder that allows guest access: it
lists the folder with a WebDAV `PROPFIND`, and downloads or deletes each file
at its own address. Enter the folder's address, like `10.0.1.111` or
`10.0.1.111:8081/scans/`. The [lambada scan
server](https://github.com/woodie/lambada)'s nginx config
(`service/lambada.nginx.conf`) is one such server.

## Installing

On a Mac, install it with Homebrew. Homebrew loads formulae only from taps you trust, so trust the
NetpressLabs tap once, then install:

```
brew trust netpresslabs/tap
brew install netpresslabs/tap/cujo
```

Each [release](https://github.com/netpresslabs/cujo/releases/latest) has a build for Apple silicon and
Intel Macs (`.tar.gz`) and for Windows on x64 and ARM (`.zip`). Unpack it and put `cujo` (or `cujo.exe`)
somewhere on your `PATH`. A winget package is on the way.

With Rust installed, you can also build it with Cargo:

```
cargo install --git https://github.com/netpresslabs/cujo
```

## Development

```
make test     # the specs, with nested output
make check    # lint and specs, quiet unless something fails
```

Testing and releasing are covered in [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).

## License

MIT
