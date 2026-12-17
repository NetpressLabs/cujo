# Picking up cujo in a new Cowork session

Cross-project conventions (git locks, pushing, comments, code style, test
structure) are in `~/workspace/woodie/docs/COWORK.md`.

## What this is

A command-line client for lambada's scan server: list, fetch, move and
delete the PDF scans it shares over WebDAV (nginx on port 80 on the scan
Pi, 10.0.1.111 at home). Started 2026-12-16 as the first real program
built in Rust, using `humane-rust` for sizes and ages and `expect-rust`
with rsspec for the specs. Created in the NetpressLabs org, like every new
project since that date.

It isn't needed: the browser page and WebDAV apps already reach the
server. It exists to be a pleasant way to grab scans from a terminal, and
to give the Rust libraries a real user, the way Zouk and Huck do for Swift
and Kotlin.

## Writing the name

Write `cujo`, lowercase in code formatting, whenever it means the command
doing something (`cujo move`, "the first run, `cujo` asks"). "Cujo", as a
proper noun, is only for the README's playful copy, where it's the dog
("Cujo doesn't mess around") and the title, "Cujo scan retriever" (Woodie,
2026-12-16). Zouk and Huck are capitalized throughout, as app names; cujo
is a command first.

## Design decisions

- **Commands, settled in conversation 2026-12-16:** bare `cujo` lists;
  `fetch`, `move` and `delete` act on every scan; `help` prints a man-page
  style text built into the binary. No `list` keyword, no `clean`, no file
  names as arguments, and no interactive menu (Woodie dislikes pico-style
  menus). File names can be added later if a real need shows up.
- **A scan is `^[0-9]{10}\.pdf$`,** the same rule lambada's own cleanup
  uses (`attachments.go`'s `scanName`). Uploaded files are listed but never
  fetched, moved or deleted, so they stay until someone deletes them in the
  browser or a WebDAV app.
- **The server is an option (`-s`), never a positional argument.** It's
  typed once, so a positional slot would only make it ambiguous with a
  command. The first run asks ("What address:") and the address is saved in
  `~/.config/cujo/server` only after the server answers.
- **Downloads go to `~/Downloads/`,** not the current directory. Woodie
  chose that over `curl -O`'s behavior because every file is a scan, and
  scans scattered across folders would be hard to find. `-o DIR` overrides.
- **`move` is the safe way to empty the server:** each scan is downloaded
  to `.NAME.part`, its size checked against the server's, renamed, and only
  then deleted. `delete` lists and asks y/N, and refuses without `-y` when
  stdin isn't a terminal.
- **Listing output matches the browser page:** an "Available files at
  ADDRESS" heading, then name, size and age, two spaces between columns,
  newest first.
- **Dependencies are small and blocking:** `ureq` without default features
  (no TLS; the server is plain HTTP), `quick-xml`, `httpdate`. `reqwest_dav`
  was considered and passed over because it brings tokio and async for
  three kinds of request; `rustydav` is GPL.

## Testing

Everything except the network is a pure function with rsspec specs:
arguments, addresses, the `PROPFIND` reply (a real reply from the Pi saved
in `tests/fixtures/lambada.xml`) and the listing format. The network code
in `src/server.rs` was tried by hand against the Pi (list and fetch only,
never delete) and against a throwaway Python WebDAV stand-in for move and
delete. Run the binary with `HOME` pointed at a scratch folder when
testing, so the real `~/Downloads` and `~/.config/cujo` aren't touched.

## Scope: done after three things

Keep cujo small (Woodie, 2026-12-16). It's complete once it 1) uses
humane-rust for real, 2) grabs scans quickly, and 3) is an example of
distributing a command-line tool with Homebrew and winget done properly.
Uploading, renaming and single-file actions stay out: `curl -T` can `PUT`
a file, and the browser page and WebDAV apps cover the rest.

Zouk's Homebrew setup is the example not to follow (a cask in a per-app
tap, bumped by a dispatch). The setup for cujo (#3) should be the
reference for how a release reaches Homebrew and winget.

How Homebrew works now (2026-12-16):

- One tap for the org, `NetpressLabs/homebrew-tap`, so later tools join
  it as `netpresslabs/tap/NAME`.
- The formula installs the release's Mac binary, not a source build.
  `brew style` rejects `url` inside `on_arm`/`on_intel`, so it picks with
  `if Hardware::CPU.arm?`.
- Homebrew refuses untrusted taps, so users run
  `brew trust netpresslabs/tap` first. That works before the tap is added.
- The release's `homebrew` job runs the tap's `bin/bump`, which takes
  each archive's checksum from `SHA256SUMS`. It pushes with a deploy key
  that can only write to the tap, so no personal token is involved.

## Specs that match lambada's

Where cujo and lambada's web page do the same job (reading the `PROPFIND`
reply, wording sizes and ages), their specs should take the same approach:
the same scenarios as contexts, one fact per `it`, each in its own
language's idiom. Neither copies the other; both get adjusted, so a demo
can put the two test runs side by side, the way next-caltrain-swift and
next-caltrain-kotlin compare.

## Still to do

- winget (#4): `NetpressLabs.Cujo` 0.1.1 was submitted 2026-12-16 as
  microsoft/winget-pkgs#509102, with komac from the woodie/winget-pkgs
  fork. Once it merges, the README's Installing gets the winget line, and
  later versions need either `komac update` run per release or a release
  job with a token that can open public PRs.
- Publishing to crates.io: the name `cujo` was free on 2026-12-16.
