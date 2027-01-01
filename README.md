# BoxMux

BoxMux turns a YAML file into a terminal interface. You describe boxes, their positions and
what goes in them: text, the output of shell scripts (run once or on an interval), menus whose
entries run scripts, interactive programs in an embedded terminal, charts, tables, or content
drawn by a plugin. BoxMux draws the boxes, runs the scripts, and handles the keyboard and the
mouse. A running instance can be controlled from other programs through a local socket.

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Crates.io](https://img.shields.io/crates/v/boxmux.svg)](https://crates.io/crates/boxmux)
[![Documentation](https://img.shields.io/badge/docs-docs.bahramj.com-blue.svg)](https://docs.bahramj.com/boxmux/)

## Installation

### A release

BoxMux is released from [bahramj.com](https://bahramj.com/products/) as signed archives, one
for each platform: Linux on x86_64 (glibc 2.34 or later) and macOS on Apple silicon (macOS 12
or later). Linux on arm64 has no release: build it from source there (`cargo install boxmux`).
Each, `boxmux-<version>-<platform>.tar.gz`, unpacks to one directory,
`boxmux/`, holding the `boxmux` program, `LICENSE`, `THIRD-PARTY-NOTICES` (the licences of the
software it is built from), this README and the ready-made configurations in `layouts/` and
`examples/`. The apt and dnf packages put all but the program in `/usr/share/doc/boxmux`.

- From the archive: unpack it anywhere and run `boxmux/boxmux`.
- With apt or dnf, from bahramj.com's package repository (each release's notes say how to add
  it): `sudo apt install boxmux` or `sudo dnf install boxmux`. The package installs under
  `/opt/boxmux`, with `/usr/bin/boxmux`.
- With Homebrew: `brew install jowharshamshiri/tap/boxmux`.

### Upgrading

`boxmux upgrade` installs the newest release of the channel the running BoxMux was published on
(`release` or `nightly`) for its platform, in place of the running program:

```bash
boxmux upgrade
```

It reads the release registry's charter and BoxMux's release manifest from bahramj.com, verifies
each signature against the root keys the release was built with, and holds the archive to the
size and SHA-256 the signed manifest gives, to its one directory, with no other entry, and to its
program saying it is the published version. A release that fails any of these is refused, naming
the reason (such as `archive_sha256_mismatch` or `manifest_signature_invalid`), and nothing is
changed; a registry it cannot reach fails, naming the address. It says which release is the
newest, and installs nothing when that is no later than the running one. A BoxMux installed by
apt, dnf or Homebrew is that manager's to upgrade: `boxmux upgrade` names its command.

### From crates.io

You need a stable Rust toolchain ([rustup](https://rustup.rs)).

```bash
cargo install boxmux
```

### From source

```bash
git clone https://github.com/jowharshamshiri/boxmux.git
cd boxmux
cargo build --release
./target/release/boxmux layouts/showcase_menu.yaml
```

The `layouts/` and `examples/` directories hold ready-made configurations to try.

A BoxMux built from source, from crates.io included, has no release line: `boxmux upgrade` says
so, and the newer source is built the same way.

## A first interface

Save this as `hello.yaml`:

```yaml
app:
  layouts:
    - id: main
      root: true
      title: Hello BoxMux
      children:
        - id: welcome
          title: Welcome
          position: {x1: 0%, y1: 0%, x2: 50%, y2: 100%}
          content: |
            Hello from BoxMux.
            Tab moves the focus, Enter runs a menu entry, q quits.

        - id: clock
          title: Clock
          position: {x1: 50%, y1: 0%, x2: 100%, y2: 40%}
          refresh_interval: 1000
          script:
            - date

        - id: actions
          title: Actions
          position: {x1: 50%, y1: 40%, x2: 100%, y2: 100%}
          tab_order: 1
          choices:
            - id: disk
              content: Disk usage
              script:
                - df -h
            - id: who
              content: Who am I
              script:
                - whoami
```

Run it:

```bash
boxmux hello.yaml
```

The clock box reruns `date` every second. Selecting a menu entry runs its script and shows the
output in a new tab of the Actions box. Positions are percentages of the parent (here the
screen) or cell counts written as strings (`"12"`). Unknown keys and invalid values are load
errors that name the place in the file.

## Command line

```
Usage: boxmux [OPTIONS] <config>
       boxmux [--socket <NAME>] <COMMAND> [ARGS]

Commands:
  replace_box_content   Show text in a box's socket tab
  replace_box_script    Replace a box's script and run it
  stop_box_refresh      Pause a box's periodic refresh
  start_box_refresh     Resume a box's periodic refresh
  replace_box           Replace a box with the one described in JSON
  add_box               Add a box, described in JSON, to a layout
  remove_box            Remove a box
  switch_active_layout  Show another layout
  redraw_screen         Draw the whole screen again, as Ctrl+L does
  spawn_pty_process     Run a script in a terminal shown in a box
  kill_pty_process      Stop the process in a box's visible tab
  restart_pty_process   Restart the process in a box's visible tab
  query_pty_status      Report on the process in a box's visible tab
  send_pty_input        Type input into the terminal in a box's visible tab
  query_text_field      Give the text of a box's text field, as JSON
  set_text_field        Put text in a box's text field
  submit_text_field     Send the text of a box's text field, as its submit key does
  send_signal           Send a signal to the process in a box's visible tab
  subscribe             Print the running instance's events as they happen, one JSON object per line, until it ends
  upgrade               Install the newest release of the channel this boxmux was published on, in place of this one
  help                  Print this message or the help of the given subcommand(s)

Arguments:
  <config>  The YAML file describing the interface

Options:
  -d, --frame-delay <MS>   Minimum time between two redraws, in milliseconds [default: 30]
      --log-file <FILE>    Write a log to FILE
      --log-level <LEVEL>  How much to log [default: info] [possible values: error, warn, info, debug, trace]
      --lock               Disable moving and resizing boxes; the YAML file is never written
      --calibrate          Highlight the cell under the mouse pointer
      --dark               Use the dark color theme regardless of the terminal
      --light              Use the light color theme regardless of the terminal
      --socket <NAME>      The control socket (default: $BOXMUX_SOCKET, or a per-user default)
  -h, --help               Print help
  -V, --version            Print version
```

- `boxmux <command> --help` shows the arguments of each control command.
- `boxmux --version` prints one line naming the version and the commit the binary was built
  from:

  ```
  boxmux <version> commit <commit>
  boxmux <version> commit <commit>-dirty
  boxmux <version> commit unknown (built without git metadata)
  ```

  `<commit>` is the full 40-character hash. `-dirty` means the source tree had changes git had
  not committed, untracked files included. A build from a tree without git metadata of its own,
  such as the crates.io package or a source tarball, says `unknown (built without git
  metadata)`. Building from a git checkout needs `git`. The form is stable, and scripts may rely
  on it: the line is exactly one of the three above, with nothing else on it.
- `boxmux --build-info`, given alone, prints one line of JSON saying what the program is:

  ```
  {"program":"boxmux","version":"<version>","commit":"<commit>","release":{"channel":"<channel>","registry":"<registry>","environment":"<environment>"}}
  ```

  `commit` is the commit `--version` names, or `null` for a build that names none (`-dirty`,
  or unknown). `release` is the release line a released boxmux follows (see
  [Upgrading](#upgrading)), or `null` for a build from source. A build is given its commit in
  `BOXMUX_SOURCE_COMMIT` (forty lower-case hexadecimal digits) when its tree has no git
  metadata of its own; given in a checkout, it must be the checkout's clean commit, or the build
  stops, naming both. A release always names the commit it was built from.
- `--log-level` needs `--log-file`. `--dark` and `--light` cannot be combined.
- The interface options cannot be combined with a control command, nor with `upgrade`, which
  reaches no running instance and so takes no `--socket` either.
- `boxmux upgrade` installs the newest release in place of the running program; see
  [Upgrading](#upgrading).
- Moving or resizing a box with the mouse writes the new position back into the YAML file,
  keeping comments and units. `--lock` turns this off. Without `--lock`, BoxMux holds a lock
  file (`<config>.lock`) so that a second instance cannot edit the same file.

### Controlling a running instance

A running BoxMux listens on a control socket: `$XDG_RUNTIME_DIR/boxmux.sock` (or
`/tmp/boxmux-<uid>.sock`) on Unix, the named pipe `boxmux-<USERNAME>` on Windows, unless
`--socket` or `$BOXMUX_SOCKET` names another. From another terminal:

```bash
boxmux replace_box_content welcome "Deployment finished" --target content
boxmux stop_box_refresh clock
boxmux switch_active_layout main
```

Scripts started by BoxMux get `BOXMUX_SOCKET` and `BOXMUX_BOX` (the id of the box they run for)
in their environment, so they can control the instance they run in. The protocol is one JSON
line per request; see the [API reference](https://docs.bahramj.com/boxmux/api/).

A program can also follow what happens in the interface: `boxmux subscribe` (the socket's
`subscribe` command) prints an event on a line of its own for each choice selected, key binding
fired, layout shown and process ended, as it happens. A choice that declares `emit: <value>`, and
nothing to run, is a button whose press only reaches the subscribers.

## Features

- **Layouts and boxes**: several layouts per file (one shown at a time, switchable over the
  socket), nested boxes positioned in percentages or cells, `anchor` with minimum and maximum
  sizes, `z_index` for overlapping boxes.
- **Scripts**: run once or every `refresh_interval` milliseconds; three execution modes:
  `Immediate` (output shown when the script ends), `Thread` (output streamed line by line) and
  `Pty` (an interactive terminal in the box). Output can go to another box
  (`redirect_output`), be appended (`append_output`), follow the newest line
  (`auto_scroll_bottom`) and be saved to a file (`save_in_file`). Shared shell functions can be
  sourced from `libs`.
- **Files**: a box with `file` shows that file and redraws it as soon as it changes, by the
  operating system's file watching rather than polling; `follow: true` keeps to the end of a
  growing log.
- **Menus**: `choices` run their scripts with Enter or a click; a choice's output opens in a tab of its own, beside the menu.
  A choice can ask for confirmation first (`confirm`), with its own text and answers, and can
  carry its own colors, selected and not, to show its priority or kind.
  A choice with `copy` copies text to the clipboard instead: `copy: true` copies its label as
  shown, `copy: <text>` copies that text. Pressing it writes `ESC ] 52 ; c ; <base64> ST` to
  your terminal, the text as UTF-8 exactly as written with no newline added, and a notice says
  what was copied, or why it could not be.
  `hot_keys` bind keys to choices, and `on_keypress` binds keys to scripts at app, layout or
  box level.
- **Tabs**: a box with several outputs (its content, its file, its script output, menu runs,
  socket updates) shows them as tabs in its top border; extra tabs can be closed.
- **Text fields**: a box with a `text_field` is a field to write in, over several lines, with
  undo, selection, word moves and paste. Enter sends the text to a script, whole, and until then
  a draft file keeps it, also when BoxMux is killed.
- **Embedded terminal**: `execution_mode: Pty` runs programs such as `htop`, `vim` or a shell in
  the box, with 256 and 24-bit color, the alternate screen, mouse reporting and scrollback, its
  lines wrapped again as the box is resized. A program's OSC 52 clipboard copy is passed on to your terminal.
- **Charts and tables**: bar, line, histogram, pie and scatter charts; tables from CSV or JSON
  with sorting, filtering and paging. Data can be inline or come from a script.
- **Plugins**: shared libraries with a small C interface can draw box content.
- **Variables**: `${NAME}` and `${NAME:default}` with values from boxes, layouts, the app or the
  environment.
- **Mouse**: click to focus, run menu entries and switch tabs; drag the top border to move a
  box and the bottom-right corner to resize it; drag over text to select it and copy it as it
  was written (with Alt held over a program that uses the mouse); scrollbars and the wheel
  scroll.
- **Keyboard**: Tab and Shift+Tab move the focus along `tab_order` (or `next_focus_id`); in a
  focused terminal every key goes to the program, Tab included, and Ctrl+] leaves it; arrows
  and Page Up/Down scroll, Ctrl+C copies the selected text, or all the focused box shows, to
  the clipboard
  (through the terminal, with OSC 52), and Ctrl+L draws the whole screen again.
- **Hyperlinks**: OSC 8 links (`ESC ] 8 ; id=<id> ; <URI> ST`, the text, `ESC ] 8 ; ; ST`) in a
  box's text or script output, in a choice's label and in what a program prints in a terminal
  box reach your terminal as links. A link wrapped or cut across lines is the same link, with
  the same id, on each line; a link written without an id gets one made from its URI. A
  malformed OSC 8 is dropped, never shown as text. BoxMux takes mouse clicks for itself, so
  open a link with the click your terminal keeps for itself while a program uses the mouse
  (Shift-click in WezTerm and kitty).
- **Colors**: 16 ANSI color names for borders, text, titles and menus, with separate colors for
  the focused box, the box under the pointer and failed runs. The light or dark default theme
  follows the terminal background, or is set with `--light` / `--dark`.

## Platforms

- Linux on x86-64 and FreeBSD: tested.
- Linux on arm64: builds from source, and is not tested on arm64 machines.
- macOS: uses the same Unix code, but is not tested on macOS machines.
- Windows 10 and later: terminals use ConPTY; scripts run in PowerShell unless `app.shell`
  says otherwise; `send_signal` is not supported; the terminal background is not queried, so
  the theme comes from `COLORFGBG`, `--light` / `--dark`, or defaults to dark.

On Unix, scripts run in `bash` unless `app.shell` is `sh` or `zsh` (`powershell` and `pwsh` are
also accepted).

## Documentation

The documentation is at [docs.bahramj.com/boxmux](https://docs.bahramj.com/boxmux/); its source is in
`docs/src/content/`.

- [User Guide](https://docs.bahramj.com/boxmux/user-guide/): building an interface step by step
- [Configuration Reference](https://docs.bahramj.com/boxmux/configuration/): every YAML setting
- [Examples](https://docs.bahramj.com/boxmux/examples/)
- [API Reference](https://docs.bahramj.com/boxmux/api/): the control socket and commands
- [Drive BoxMux as a Live Control Panel](https://docs.bahramj.com/boxmux/live-control-panel/): another
  program keeps the screen current and hears back from its buttons
  ([`examples/live-panel/`](examples/live-panel))
- [PTY Features](https://docs.bahramj.com/boxmux/pty-features/): interactive programs in boxes
- [Data Visualization](https://docs.bahramj.com/boxmux/data-visualization/): charts and tables
- [Plugin System](https://docs.bahramj.com/boxmux/plugin-system/): writing plugins
- [Variables](https://docs.bahramj.com/boxmux/variables/)
- [Advanced Features](https://docs.bahramj.com/boxmux/advanced-features/)
- [Troubleshooting](https://docs.bahramj.com/boxmux/troubleshooting/)

## Development and testing

```bash
cargo build
cargo test                    # unit tests, runtime tests and end-to-end tests
cargo test --test live_ux     # only the end-to-end tests (the real binary in a pseudo-terminal)
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

The same checks run on Ubuntu x86-64, Windows 11 x86-64 and FreeBSD x86-64 virtual machines
(formatting on Linux and FreeBSD only). See [CONTRIBUTING.md](CONTRIBUTING.md) for the project layout and conventions. Each release's notes
are published with it on bahramj.com.

## License

MIT. See [LICENSE](LICENSE).
