---
title: Features
description: Overview of what BoxMux does, with links to the pages that describe each part.
---


This page lists what BoxMux does today. Each section links to the page with the details.

## Configuration

- One YAML file describes the whole interface: `app` holds `layouts`, and layouts hold boxes,
  which can hold more boxes.
- The file is checked when it is loaded: against a JSON schema, then for consistency (unique
  ids, existing `redirect_output` and `next_focus_id` targets, `min_*` not larger than
  `max_*`, and so on). Unknown keys are errors. Errors name the location, for example
  `app.layouts[0] ('main').children[1] ('logs').border_color`; YAML syntax errors show the line
  and column.
- Variables: `${NAME}` and `${NAME:default}` are substituted in every string, with values from
  the box, its enclosing boxes, the layout, the app and the environment. See
  [Variables](variables.md).

See the [Configuration Reference](configuration.md).

## Layouts and boxes

- Several layouts per file. The layout marked `root: true` (or the first one) is shown at
  start; another can be shown with the `switch_active_layout` control command.
- Box positions (`x1`, `y1`, `x2`, `y2`) are percentages of the parent (`"50%"`, up to two
  decimals) or cell counts written as strings (`"12"`).
- `anchor`, `min_width`, `min_height`, `max_width` and `max_height` constrain a box's size
  around a fixed point.
- `z_index` decides which of two overlapping sibling boxes is drawn on top.
- `overflow_behavior`: `scroll` (default, with scrollbars on the border), `wrap` or `truncate`.
- `title_position`: `left`, `center` or `right`.
- `padding`: empty cells between the border and the content, per side; `content_align`: `center` (default) or `top_left` for text that fits.
- Colors: 16 ANSI color names for borders, text, titles and menus, with separate settings for
  the focused box (`selected_*`), the box under the pointer (`highlighted_*`) and boxes whose
  last run failed (`error_*`). Colors are inherited from enclosing boxes and the layout.
- A light and a dark default theme. The theme follows the terminal background (asked with
  OSC 11 on Unix, or read from `COLORFGBG`), or is forced with `--light` / `--dark`.
- OSC 8 hyperlinks in box text, script output, choice labels and terminal boxes reach the
  terminal as links, one link on every line they wrap onto.

## Files

- `file` shows a file in a box and redraws it in the next frame whenever it changes, as the
  operating system reports it (inotify, kqueue, ReadDirectoryChangesW), with no
  polling. A missing file shows that the box waits for it.
- `follow: true` shows the file as a log: appended text is added, and the box keeps to the
  bottom while the reader is there.

## Scripts

- `script` runs in a shell (`bash` by default on Unix, PowerShell on Windows; set with
  `app.shell`).
- `refresh_interval` (milliseconds) reruns it; a run still in progress is not started again.
  Intervals are inherited from enclosing boxes and the layout.
- `execution_mode`: `Immediate` (default; output shown when the script ends), `Thread` (output
  streamed line by line) or `Pty` (an interactive terminal).
- `redirect_output` sends the output to another box, `append_output` appends instead of
  replacing, `auto_scroll_bottom` keeps the newest line in view, and `save_in_file` writes the
  output to a file.
- `libs` lists script files sourced before every script.
- Scripts get `BOXMUX_SOCKET` and `BOXMUX_BOX` in their environment, and the script of a
  choice that asks first gets the answer chosen in `BOXMUX_OPTION`.
- When BoxMux exits, also after a crash, every script that is still running is stopped with
  everything it started (its process group on Unix, its process tree on Windows). A background
  process whose script has already finished and that let go of the script's output
  (`server >/dev/null 2>&1 &`) is detached and keeps running.

## Menus, keys and tabs

- `choices` are menu entries. Enter or a click on the label runs the selected entry; its
  output opens a tab in the box (or in the `redirect_output` box), and the entry shows ` …`
  while it runs. A choice with `output: none` discards its output and opens no tab; a failure
  shows a notice.
- A menu replaced over the control socket keeps the selected entry, by id, and its scroll.
- A choice with `confirm` asks first, in a window over the layout with its own text and
  answers, and runs only on an answer that does not cancel.
- A `text_field` is a box to write in, over several lines, with undo, selection, word moves and
  paste; its text goes to a script whole when it is sent, and is kept in a draft file until
  then.
- A choice with `copy` copies its label (`copy: true`) or a declared text to the clipboard
  through the terminal (OSC 52) instead of running a script, and a notice says what it copied.
- `hot_keys` bind key names to choice ids; `on_keypress` binds key names to scripts in the
  app, a layout or a box.
- A box with several outputs shows them as tabs in its top border. Tabs opened by runs can be
  closed with `×`, which also stops their process.

See [Interactive UI](interactive-ui.md) and [Stream Architecture](stream-architecture.md).

## Embedded terminals

- `execution_mode: Pty` runs a program in a pseudo-terminal sized to the inside of the box.
- The focused terminal receives every key, Tab and Shift+Tab included, and pasted text. Ctrl+]
  takes the focus out of it, and `hot_keys` and `on_keypress` can bind Ctrl+] to act as it
  leaves. Mouse events reach the program when it asks for mouse reporting.
- The emulator handles 256 and 24-bit color, the alternate screen, scroll regions, line drawing
  characters, wide characters, mouse modes and window titles (shown as the tab label), and
  keeps scrollback. Its text is wrapped again as the box is resized.
- Terminal processes can be started, stopped, restarted, queried and sent input through the
  control socket.

See [PTY Features](pty-features.md).

## Charts, tables and plugins

- Charts: `chart_type` `bar`, `line`, `histogram`, `pie` or `scatter`, with data from
  `chart_data` or the box's script output.
- Tables: `table_data` in CSV or JSON (or the script output), with `table_config` for
  sorting, filtering, paging, border styles, row numbers and column widths.
- Plugins: shared libraries with a C interface draw the content of boxes that set
  `plugin_component`.

See [Data Visualization](data-visualization.md) and [Plugin System](plugin-system.md).

## Mouse and keyboard

- Click a box to focus it, a menu label to run it, a tab to show it, `×` to close it.
- Drag a box's top border to move it, and its bottom-right corner (`⋱`) to resize it. The new
  position is written back into the YAML file, keeping comments and each edge's unit. `--lock`
  disables this.
- Click a scrollbar track to jump, drag its knob to scroll; the wheel scrolls the box under the
  pointer.
- Tab and Shift+Tab move the focus along `tab_order`; `next_focus_id` overrides the next box.
  In a focused terminal they go to the program, and Ctrl+] moves the focus on.
- Up and Down move the menu selection or scroll; Left and Right scroll sideways; Page Up and
  Page Down scroll a page (with Shift, sideways); Home and End go to the start and end of the
  lines; Ctrl+Home and Ctrl+End go to the top and bottom.
- Drag over text in any box to select it and copy it as it was written, wrapped lines joined;
  double and triple clicks select a word and a line.
- Ctrl+C copies the selected text, or all of the focused box's visible tab, to the clipboard
  through the terminal (OSC 52).
- `q` quits.

## Control socket

- A running instance listens on a local socket (a Unix socket file, or a named pipe on
  Windows).
- Commands: `replace_box_content`, `replace_box_script`, `stop_box_refresh`,
  `start_box_refresh`, `replace_box`, `add_box`, `remove_box`, `switch_active_layout`,
  `redraw_screen`, `spawn_pty_process`, `kill_pty_process`, `restart_pty_process`, `query_pty_status`,
  `send_pty_input`, `query_text_field`, `set_text_field`, `submit_text_field` and `send_signal`
  (Unix only).
- `replace_box_content` writes to the box's socket tab, or with `target: content` replaces
  the box's own content in place.
- Each is available as a `boxmux` subcommand and as a JSON request. Boxes added or replaced
  through the socket are checked like boxes in the YAML file.

See the [API Reference](api.md).

## Command line and diagnostics

- `--frame-delay` sets the minimum time between redraws; the screen is only redrawn when
  something changed.
- `--log-file` and `--log-level` write a log.
- `--calibrate` highlights the cell under the mouse pointer.
- Errors and short messages appear on the bottom row of the screen for a few seconds.

## Platforms

Linux (x86-64 and arm64), FreeBSD, macOS (same code as other Unix systems, not tested on
macOS machines) and Windows 10 or later (ConPTY; `send_signal` is not available).
