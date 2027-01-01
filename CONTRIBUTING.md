# Contributing to BoxMux

Thanks for helping. This guide covers how the code is organized, how to build and test it, and
how a release is built.

## Code of conduct

Be respectful and constructive. Harassment or personal attacks are not tolerated; maintainers may
remove comments, commits or contributors that break this rule.

## Getting started

You need a stable Rust toolchain (install it with [rustup](https://rustup.rs)), `git` (the build
reads the commit of the checkout for `boxmux --version`) and, to work on the documentation site,
Node.js 20 or newer.

```bash
git clone https://github.com/jowharshamshiri/boxmux.git
cd boxmux
cargo build
cargo run -- layouts/showcase_menu.yaml
```

Press `q` to quit. Run `cargo run -- --help` for the command line.

## Project structure

```
src/
  main.rs            command line: running an interface, and the control commands
  lib.rs             the library the binary and the tests use
  model/             configuration: app, layouts, boxes, choices, streams, positions,
                     appearance values, variables, in-place YAML editing
  validation.rs      the JSON schema check and the consistency checks
  render/            drawing: the screen buffer, styled text, the theme, box views
                     (used for drawing and for mouse hit-testing), tab bar, scrollbars
  runtime/           the event loop: input, script runs, the executor, PTY sessions,
                     socket commands, the terminal display
  socket/            the control socket: protocol, client and server
  platform/          Unix and Windows specifics: shells, process trees, signals
  terminal/          the terminal emulator behind PTY boxes
  chart.rs, table.rs charts and tables drawn as text
  plugin.rs          loading plugins through the C ABI
  text.rs            cleaning script output for display
  text_field.rs      the text of a text field: its cursor, rows, selection and undo
  upgrade/           `boxmux upgrade`: finding, verifying and installing the newest release
build.rs, build/commit.rs  the commit `boxmux --version` and `--build-info` name, found or given
                           (tested by tests/version.rs)
build/release_line.rs     the release line a release build bakes in (tested by tests/release_line.rs)
tools/boxmux-dist         builds a release archive of the platform it runs on
schemas/app_schema.json   the configuration schema (kept in sync with the model by a test)
api-spec.json             the control protocol schema (kept in sync by a test)
layouts/, examples/       configurations shipped as demos; every one must load
examples/plugins/gauge    an example plugin
tests/live_ux.rs          end-to-end tests of the real binary in a pseudo-terminal
scripts/                  documentation deployment
docs/                     the documentation site (SvelteKit)
```

## Making changes

- Fix causes, not symptoms. Invalid configuration and impossible states are rejected with a
  clear error that names where the problem is; nothing is silently ignored or guessed.
- Keep one way of doing each thing. When behaviour changes, update the code, the schema, the
  shipped layouts, the tests and the documentation together.
- Every bug fix comes with a test that fails without the fix. Tests check behaviour (what the
  user sees, what the program does), not the shape of the implementation.
- Shipped layouts and documentation examples must load; `cargo test` checks the layouts.

### Code style

```bash
cargo fmt
cargo clippy --all-targets -- -D warnings
```

Both must pass. Write comments that explain why, in plain sentences; leave out comments that
restate the code.

### Commit messages

Use a short imperative summary line (`Fix tab bar scrolling past the last tab`), a blank line,
then what changed and why. One logical change per commit.

## Testing

```bash
cargo test                      # unit tests, runtime tests and the end-to-end tests
cargo test --test live_ux       # only the end-to-end tests
cargo test render::             # one module
```

- Unit tests live next to the code they test (`#[cfg(test)] mod tests`); tests that span modules
  are in `src/tests/`.
- `src/runtime/tests.rs` runs the real runtime against an in-memory display: configuration in,
  keyboard and mouse events in, frames out, with real scripts.
- `tests/live_ux.rs` runs the `boxmux` binary in a pseudo-terminal (ConPTY on Windows) and drives
  it with keys and mouse sequences. It reads the screen back through a small terminal emulator
  that shows each synchronized update whole, as WezTerm does, however the pseudo-terminal splits
  the output into reads. A test checks what boxmux shows or wrote only once it has waited for
  that whole state (`wait_for_text`, `wait_until`, `wait_for_screen`, `wait_for_exit`, which
  reads until the output ends), never after a fixed time: how soon output arrives, and in what
  pieces, differs between machines and with their load. Only a check that something does not
  happen waits a fixed time.
- Every test waits on the event it checks: a script's output or exit, a terminal's screen, a
  process going away. A wait fails only when its hang bound passes (two minutes: `HANG_BOUND`
  in `src/tests/mod.rs` and `tests/panic_cleanup.rs`, `TIMEOUT` in `tests/live_ux.rs`), and says
  what it waited for. The bound catches a hang, not a slow machine: a loaded machine can take
  seconds to start one process. A program a test needs running sleeps ten minutes, longer than
  the bound, so only being stopped ends it while the test looks.

### Cross-platform runs

Besides `cargo test` on a developer's machine, the whole suite runs on virtual machines of the
other supported operating systems. The machines and the scripts that drive them are kept outside
this repository:

| Machines | What runs |
|----------|-----------|
| Ubuntu x86-64 | formatting, clippy, all tests |
| Windows 11 x86-64 | clippy, all tests |
| FreeBSD x86-64 | formatting, clippy, all tests |

Each run stops at the first check that fails (formatting, then clippy) and reports every test's
outcome. There is no Linux arm64 run: the only arm64 machine is emulated on x86-64, and too slow
to run the suite. macOS is covered by the Unix code path but there are no macOS machines to test
on.

## Documentation

`docs/` holds two sites: [boxmux.com](https://boxmux.com), the home page, and the documentation at
[docs.bahramj.com/boxmux](https://docs.bahramj.com/boxmux/), built from the Markdown in
`docs/src/content/`.

```bash
cd docs
npm ci
npm run dev:docs    # local preview of the documentation; dev:home for boxmux.com
npm run build       # type-check, then build both, in docs/build/docs and docs/build/home
```

Each Markdown file is a page at `/boxmux/<path>/` (a folder's `index.md` is the folder's page), a
file of its own that holds all its text, so a page loaded directly or linked from elsewhere is
that page. A page that fails to build, or a link to a page or a heading that is not there, fails
the build. [docs/README.md](docs/README.md) says how a page is written.

The documentation is published with each release, from the commit released. The addresses it had
under boxmux.com/docs/ lead to the same page there. `scripts/deploy-site.sh` builds boxmux.com and
publishes it to the `gh-pages` branch, which serves it.

## Releasing

BoxMux is released from bahramj.com's release line, as the other apps published there are: a
release builds the archive of each platform on a machine of that platform, signs the manifest
that lists them, makes the apt, rpm and Homebrew packages from those archives, and publishes the
crate to crates.io. The release's notes are written there too; this repository keeps no
changelog. What a release needs from this repository is `tools/boxmux-dist`:

```bash
cargo run --locked -p boxmux-dist -- release --platform linux-x86_64 \
    --notices THIRD-PARTY-NOTICES --out-dir out/dist
```

It builds `boxmux` for the platform it runs on (`linux-x86_64`, `darwin-arm64` or
`windows-x86_64`; Linux on arm64 is not released, and is built from source)
with the release line in its environment, the five variables `build/release_line.rs` names, and
writes
`boxmux-<version>-<platform>.tar.gz` (a `.zip` for Windows), whose one directory `boxmux/` holds
the program, `LICENSE`, `README.md`, `THIRD-PARTY-NOTICES` and the demo configurations
(`layouts/*.yaml`, `examples/*.yaml` and `examples/*.sh`), and nothing else: an AppleDouble `._` file among them
stops the release, naming it. `--notices` names the file holding the notices of the third-party
software the program is built from, the licence of each crate compiled for that platform: the
release makes them from `Cargo.lock`, and no archive is made without them. It stops, saying why,
unless
`version.txt` and `Cargo.toml` agree, the release line is given whole and the program carries
it, the program carries no path of the machine it was built on, and `boxmux --version` and
`boxmux --build-info` name the version, the release line and the commit it was built from. That
commit is the checkout's own HEAD, which must hold nothing else; a tree with no git metadata of
its own, as a release guest's is, is given it in `BOXMUX_SOURCE_COMMIT`, without which it stops,
and in a checkout a commit given that is not its own stops it too. The same files make the same archive, byte for byte.

On Linux the program runs on glibc 2.34 or later (`glibc` on the platform), and is linked for
it by zig, which must be on `PATH` (the release guest's is zig 0.14.1): `zig cc` for
`x86_64-linux-gnu.2.34` links against stand-ins of glibc 2.34's libraries, so each symbol the
program takes from glibc is bound to a version that glibc has. Linked against the building
machine's own glibc, the program would need what that glibc has: std references `pidfd_spawnp` and
`pidfd_getpid` (glibc 2.39) weakly, and runs without them, but linked against glibc 2.39 or newer
it needs `GLIBC_2.39` weakly, and the loader of an older glibc says on standard error, each time
the program starts, `weak version 'GLIBC_2.39' not found`, a line a tool reading the output of
`boxmux --version` takes for BoxMux's. Linked by zig, a weak reference to a symbol glibc 2.34 has
not carries no version, and the program uses the symbol where the running glibc has it. zig's
linker and its cache are made in a temporary folder outside cargo's build folder, and removed when
the build ends. The release stops, naming each, when the program needs any `GLIBC_` version newer
than 2.34, weak or not. boxmux-dist's tests link a program that starts a process and calls
`hypot` (glibc 2.35) as a release does, and check that it needs nothing newer than glibc 2.34 and
that its reference to `pidfd_spawnp` carries no version; and check that a program needing a newer
version of a library of their own that stands for glibc, weakly or not, is refused, naming the
version. They need `zig`, `cc` and `readelf` on `PATH`, and fail naming the one they do not find.

A build given no release line, `cargo build` and `cargo install` included, is a build from
source: `boxmux upgrade` says it has no release line to follow.
