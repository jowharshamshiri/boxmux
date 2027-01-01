---
title: Configuration Reference
description: Complete reference for BoxMux YAML configuration files - file structure, layouts, boxes, positioning, choices, and all configuration options
---


## Table of Contents

- [File Structure](#file-structure)
- [Application Configuration](#application-configuration)
- [Layout Configuration](#layout-configuration)
- [Box Configuration](#box-configuration)
- [Position Configuration](#position-configuration)
- [Content and Tabs](#content-and-tabs)
- [File Boxes](#file-boxes)
- [Choice Configuration](#choice-configuration)
- [Script Configuration](#script-configuration)
- [PTY Configuration](#pty-configuration)
- [Text Fields](#text-fields)
- [Keyboard Configuration](#keyboard-configuration)
- [Focus and Navigation](#focus-and-navigation)
- [Overflow and Scrolling](#overflow-and-scrolling)
- [Padding and Alignment](#padding-and-alignment)
- [Text Width](#text-width)
- [Color Reference](#color-reference)
- [Chart Configuration](#chart-configuration)
- [Table Configuration](#table-configuration)
- [Plugin Configuration](#plugin-configuration)
- [Layering](#layering)
- [Mouse and Clipboard](#mouse-and-clipboard)
- [Variable System](#variable-system)
- [Validation](#validation)
- [Examples](#examples)
- [Common Patterns](#common-patterns)

## File Structure

A BoxMux configuration is one YAML file with a single top-level key, `app`:

```yaml
app:
  layouts:            # Required: one or more layouts
    - id: main
      children:
        - id: hello
          position: {x1: 0%, y1: 0%, x2: 100%, y2: 100%}
          content: 'Hello'
  # libs:             # Optional: script files sourced before every script
  # variables:        # Optional: values for ${NAME} substitution
  # hot_keys:         # Optional: keys that run menu choices
  # on_keypress:      # Optional: keys that run scripts
  # shell:            # Optional: the shell scripts run in
  # plugins:          # Optional: plugin libraries
```

Every object accepts only the keys listed in this reference. An unknown or misspelled key is a load error; it is never ignored.

Run a configuration with:

```bash
boxmux my-config.yaml
```

## Application Configuration

### Root Application (`app`)

| Property | Type | Required | Default | Description |
|----------|------|----------|---------|-------------|
| `layouts` | `array[Layout]` | Yes | - | The layouts. At least one is required. |
| `libs` | `array[string]` | No | - | Script files sourced before every script. Relative paths are relative to the YAML file. |
| `variables` | `object` | No | - | Variables for `${NAME}` substitution in the whole file. |
| `hot_keys` | `object` | No | - | Key name to choice id. The key runs that choice. |
| `on_keypress` | `object` | No | - | Key name to script lines. Runs in the background; output is not shown. |
| `shell` | `string` | No | `bash` (`powershell` on Windows) | The shell scripts run in: `bash`, `sh`, `zsh`, `powershell` or `pwsh`. |
| `plugins` | `array[{path}]` | No | - | Plugin libraries that draw `plugin_component` boxes. |

```yaml
app:
  shell: bash
  libs:
    - lib/utils.sh
  variables:
    APP_NAME: "BoxMux Dashboard"
  hot_keys:
    F5: refresh_status
  layouts:
    - id: main
      title: '${APP_NAME}'
      children:
        - id: actions
          title: Actions
          position: {x1: 0%, y1: 0%, x2: 30%, y2: 100%}
          tab_order: 1
          choices:
            - id: refresh_status
              content: 'Status [F5]'
              script: [uptime]
```

## Layout Configuration

A layout is one screen of boxes. The layout with `root: true` is shown at start; without one, the first layout is shown. At most one layout may be `root`.

### Layout Properties

| Property | Type | Required | Default | Description |
|----------|------|----------|---------|-------------|
| `id` | `string` | Yes | - | Unique layout id. |
| `title` | `string` | No | - | Shown as the terminal window title while the layout is shown. |
| `root` | `boolean` | No | `false` | Show this layout at start. |
| `children` | `array[Box]` | No | - | The top-level boxes. |
| `refresh_interval` | `integer` | No | - | Default `refresh_interval` (milliseconds) for the boxes of the layout. |
| `fill` | `boolean` | No | `true` | `false` leaves the terminal's own background behind the boxes. Also the default for boxes. |
| `fill_char` | `char` | No | `' '` | Character that fills the screen behind the boxes. Also the default for boxes. |
| `selected_fill_char`, `highlighted_fill_char` | `char` | No | - | Defaults for the boxes of the layout. |
| `overflow_behavior` | `string` | No | `scroll` | Default for the boxes of the layout. |
| `title_position` | `string` | No | `center` | Default for the boxes of the layout. |
| `padding` | `object` | No | `{top: 0, bottom: 0, left: 1, right: 1}` | Default for the boxes of the layout, side by side. See [Padding and Alignment](#padding-and-alignment). |
| `content_align` | `string` | No | `center` | Default for the boxes of the layout. |
| `on_keypress` | `object` | No | - | Key name to script lines, active while the layout is shown. |
| `variables` | `object` | No | - | Variables for the strings inside this layout. |
| Color settings | `string` | No | theme | Every color setting listed under [Color Reference](#color-reference). Boxes use them when they do not set their own. |

The layout's `fg_color` and `bg_color` also color the screen behind the boxes.

### Example Layout

```yaml
app:
  layouts:
    - id: dashboard
      root: true
      title: 'My Dashboard'
      border_color: green
      title_fg_color: bright_yellow
      children:
        - id: header
          position: {x1: 0%, y1: 0%, x2: 100%, y2: 20%}
          content: 'Welcome'
```

## Box Configuration

Boxes are the building blocks of a layout. A box can show static text, a menu, script output, a terminal, a chart, a table or plugin output, and it can contain other boxes.

### Box Properties

| Property | Type | Required | Default | Description |
|----------|------|----------|---------|-------------|
| `id` | `string` | Yes | - | Box id, unique across the whole file. |
| `position` | `Position` | Yes | - | Edges of the box. See [Position Configuration](#position-configuration). |
| `title` | `string` | No | - | Text in the top border. |
| `anchor` | `string` | No | `Center` | The point that stays in place when `min_*`/`max_*` change the size. |
| `min_width`, `min_height`, `max_width`, `max_height` | `integer` | No | - | Size limits in cells (at least 1). |
| `children` | `array[Box]` | No | - | Boxes inside this box. |
| `content` | `string` | No | - | Static text. |
| `file` | `string` | No | - | A file to show, redrawn whenever it changes. See [File Boxes](#file-boxes). |
| `follow` | `boolean` | No | `false` | Show `file` as a log that grows at its end, kept to the bottom. Needs `file`. |
| `choices` | `array[Choice]` | No | - | A menu. See [Choice Configuration](#choice-configuration). |
| `text_field` | `object` | No | - | A field to write text in. See [Text Fields](#text-fields). |
| `script` | `string` or `array[string]` | No | - | Script whose output the box shows. |
| `execution_mode` | `string` | No | `Immediate` | `Immediate`, `Thread` or `Pty`. |
| `refresh_interval` | `integer` | No | inherited | Milliseconds between runs of the script (at least 1). |
| `redirect_output` | `string` | No | - | Box id that shows the output of this box's script and key handlers. |
| `append_output` | `boolean` | No | `false` | Add new output after the old output instead of replacing it. |
| `save_in_file` | `string` | No | - | File the script output is written to after each run. |
| `auto_scroll_bottom` | `boolean` | No | `false` | Scroll to the bottom when new output arrives. |
| `on_keypress` | `object` | No | - | Key name to script lines, active while the box has focus. |
| `variables` | `object` | No | - | Variables for this box and the boxes inside it. |
| `tab_order` | `integer` | No | - | Position in the Tab focus order (0 or more). Boxes without one are skipped by Tab. |
| `next_focus_id` | `string` | No | - | Box that Tab moves to from this box. |
| `selected` | `boolean` | No | `false` | Give this box the focus when the layout is first shown. |
| `overflow_behavior` | `string` | No | inherited, else `scroll` | `scroll`, `wrap` or `truncate`. |
| `horizontal_scroll`, `vertical_scroll` | `number` | No | `0` | Initial scroll position, in percent (0 to 100). |
| `title_position` | `string` | No | inherited, else `center` | `left`, `center` or `right`. |
| `padding` | `object` | No | inherited, else `{top: 0, bottom: 0, left: 1, right: 1}` | Empty cells between the border and the content: `top`, `bottom`, `left` and `right`, each inherited on its own. See [Padding and Alignment](#padding-and-alignment). |
| `content_align` | `string` | No | inherited, else `center` | `center` or `top_left`: where text that fits goes. |
| `z_index` | `integer` | No | `0` | Drawing order among sibling boxes. Higher is on top. |
| `fill` | `boolean` | No | inherited, else `true` | `false` leaves the background unpainted, so what is beneath shows through. |
| `fill_char`, `selected_fill_char`, `highlighted_fill_char` | `char` | No | inherited, else `' '` | Character that fills empty cells, normally, when focused, and under the mouse pointer. |
| `chart_type`, `chart_data` | `string` | No | - | See [Chart Configuration](#chart-configuration). |
| `table_data`, `table_config` | `string`, `object` | No | - | See [Table Configuration](#table-configuration). |
| `plugin_component`, `plugin_config` | `string`, `object` | No | - | See [Plugin Configuration](#plugin-configuration). |
| Color settings | `string` | No | inherited, else theme | See [Color Reference](#color-reference). |

"Inherited" means the value comes from the nearest enclosing box that sets it, else from the layout.

A box always has a border when it is at least 2 by 2 cells. There is no setting to turn the border off.

## Position Configuration

A box's `position` has four edges, `x1`, `y1`, `x2` and `y2`. Each edge is a string in one of two forms:

- A percentage with up to two decimals: `"50%"`, `"33.25%"`. `0%` is the first cell of the parent and `100%` is its last cell.
- A cell count: `"12"`. This is an offset in cells from the parent's first cell. It is clamped to the parent's last cell.

Write cell counts in quotes. An unquoted `12` is a YAML number, and the loader rejects it because positions must be strings. Unquoted percentages such as `50%` are already strings in YAML.

Positions are relative to the parent box, including its border, or to the screen for top-level boxes. Both edges are part of the box, so `x1: 0%` and `x2: 50%` cover the first half of the columns plus the middle column. If an edge is given before its opposite edge (for example `x2` left of `x1`), the two are swapped.

### Position Properties

| Property | Type | Required | Description |
|----------|------|----------|-------------|
| `x1` | `string` | Yes | Left edge |
| `y1` | `string` | Yes | Top edge |
| `x2` | `string` | Yes | Right edge |
| `y2` | `string` | Yes | Bottom edge |

### Position Formats

```yaml
# Percentages of the parent
- id: percent_box
  position:
    x1: 10%
    y1: 20%
    x2: 90%
    y2: 80%

# Cell offsets inside the parent (quoted)
- id: cell_box
  position: {x1: "2", y1: "1", x2: "40", y2: "10"}

# Mixed units: three rows high, half the width
- id: mixed_box
  position: {x1: "0", y1: "0", x2: 50%, y2: "2"}
```

Boxes that share an edge value, such as `x2: 50%` on one box and `x1: 50%` on the next, overlap by one column, so their borders sit on the same column.

### Size Limits and Anchor

`min_width`, `min_height`, `max_width` and `max_height` (in cells) grow or shrink the box after its position is worked out. The `anchor` is the point that stays in place: `TopLeft`, `TopRight`, `BottomLeft`, `BottomRight`, `Center` (the default), `CenterTop`, `CenterBottom`, `CenterLeft` or `CenterRight`. After resizing, the box is moved back inside its parent if it left it. A minimum larger than the maximum is a load error.

```yaml
- id: dialog
  position: {x1: 30%, y1: 30%, x2: 70%, y2: 70%}
  min_width: 40
  max_height: 12
  anchor: Center
  content: 'At least 40 columns wide, at most 12 rows high'
```

### Position Examples

```yaml
- id: full_screen
  position: {x1: 0%, y1: 0%, x2: 100%, y2: 100%}

- id: top_half
  position: {x1: 0%, y1: 0%, x2: 100%, y2: 50%}

- id: left_sidebar
  position: {x1: 0%, y1: 0%, x2: 20%, y2: 100%}

- id: bottom_rows   # the last three rows
  position: {x1: 0%, y1: 100%, x2: 100%, y2: 100%}
  min_height: 3
  anchor: BottomLeft
```

## Content and Tabs

A box shows one tab for each source of content it has, in this order:

- **Content**: the `content` text.
- **File**: the `file`'s text.
- **Choices**: the `choices` menu.
- **Text**: the `text_field`, the only content of its own such a box has.
- **Output**: the output of the box's `script`.

A box with one tab shows its `title` in the top border. A box with several tabs shows them in the top border instead; click a tab to switch to it. Runs started later get their own tab when they print something (a terminal run: when it starts), which can be closed with its `×`. These include choice runs, box key handler runs, output redirected from other boxes, and processes started through the control socket. Closing such a tab stops its process. When the tabs do not fit, `◀` and `▶` arrows scroll the tab bar.

Text that fits in the box is centered horizontally and vertically. The content area keeps a one-column margin inside the border. A terminal (`execution_mode: Pty`) fills the whole inside of the border.

Script output, `content` and a `file`'s text keep their SGR color sequences, so colored output is shown in color, and their OSC 8 hyperlinks, which your terminal shows as links (see [Hyperlinks](styling/theme.md#hyperlinks)). The sequences are read as a terminal box reads them: the attributes and colors [PTY Features](pty-features.md#terminal-emulator) lists, with parameters separated by semicolons and a parameter's sub-parameters by colons, so `4:3` is a (curly) underline and `38:2::r:g:b` a 24-bit color. Other control sequences are removed.

## File Boxes

A box with `file` shows that file in its File tab and redraws it in the next frame whenever the file changes. The operating system reports each change (inotify on Linux, kqueue on macOS and the BSDs, ReadDirectoryChangesW on Windows), so a file box needs no `refresh_interval` and does not poll. A relative path is relative to the YAML file, and variables work in it as in any other value.

```yaml
- id: status
  title: Deploy status
  position: {x1: 0%, y1: 0%, x2: 50%, y2: 30%}
  file: state/deploy-status.txt

- id: build
  title: Build log
  position: {x1: 0%, y1: 30%, x2: 100%, y2: 100%}
  file: ${BUILD_DIR}/build.log
  follow: true
```

| State of the file | What the File tab shows |
|-------------------|-------------------------|
| It exists | Its text. A file written to a new file and renamed over the old one, as editors save, is shown as it is after the rename. |
| It does not exist, or a folder of its path does not | "Waiting for this file to appear:" and the path as configured, dimmed. The file is shown as soon as it is created, also when the folders of its path are created first. A file that is removed shows this again. |
| It is a folder, cannot be read, or cannot be watched | The reason and the path, in the box's error colors. |

### Following a log

With `follow: true` the file is a log that grows at its end:

- The tab opens at the end of the file.
- What is written to the end is added to the tab; only the added part is read. A line still being written shows as the last line until it is finished.
- While the view is at the bottom, it stays at the bottom as lines are added. Scroll up to read, and the view stays where it is; scroll back to the bottom to follow again.
- A log that is truncated or replaced (rotated) is read again from its start.

Without `follow`, the whole file is read again at each change, and the scroll position is kept.

## Choice Configuration

Choices make a menu inside a box.

### Choice Properties

| Property | Type | Required | Default | Description |
|----------|------|----------|---------|-------------|
| `id` | `string` | Yes | - | Choice id, unique across the whole file. |
| `content` | `string` | No | the id | The label shown in the menu. |
| `script` | `string` or `array[string]` | No | - | Script run when the choice is activated. |
| `confirm` | `object` | No | - | Ask before the script runs: see [Confirmation](#confirmation). Requires a `script`. |
| `copy` | `true` or `string` | No | - | Activating the choice copies text to the clipboard instead of running a script: `true` copies the label as the menu shows it, without its colors or links; a string copies that string. See [Copy Choices](#copy-choices). |
| `execution_mode` | `string` | No | `Immediate` | `Immediate`, `Thread` or `Pty`. |
| `emit` | `string` | No | - | Activating the choice tells the control socket's subscribers this value with the choice, and runs nothing: see [subscribe](api.md#subscribe). A choice with `emit` has no `script`. |
| `output` | `string` | No | `tab` | `tab`: the output opens a tab, as below. `none`: the output is discarded and no tab opens; a failure is told in a notice. Requires a `script`. |
| `redirect_output` | `string` | No | - | Box id that shows the output. Requires a `script`. |
| `append_output` | `boolean` | No | `false` | Add new output after the old output instead of replacing it. |
| `fg_color`, `bg_color` | color name | No | the box's menu colors | The entry's own text and background colors: see [Choice Colors](#choice-colors). |
| `selected_fg_color`, `selected_bg_color` | color name | No | the box's selected-entry colors | The entry's own colors while it is the selected entry. |

Up and Down move the selection (marked with `►`) and wrap around. Enter, or a click on a label, runs the selected choice. While the script runs, the label ends with ` …`. Activating a choice that is still running does not start it again.

A program can change a menu while someone reads it by replacing its box over the control socket (`replace_box`). The selection stays on the entry of the same `id` when the new menu has one, and the menu stays scrolled to the rows it showed, moving only as far as it takes to keep that entry in view. When the new menu has no entry of that id, its first entry is selected, and it is scrolled as the new box says: to its top unless it sets `vertical_scroll`.

What a choice's run shows depends on its `execution_mode`:

- `Immediate` and `Thread`: the output opens in its own tab, labelled with the choice's label, in the box itself or in the `redirect_output` box, when the script first prints something (an `Immediate` script prints when it ends). The tab opens beside the others and does not take the box's view: click it to see the output. A script that prints nothing opens no tab, and the box keeps showing what it showed; if it fails, a notice at the bottom of the screen says so.
- `Pty`: the choice's terminal opens in its own tab when the choice starts and is shown at once, since it takes the keyboard. Activating the choice while its program runs shows the terminal again.

A choice with `output: none` runs its script with the output discarded: no tab opens anywhere, whatever the script prints, and the box keeps showing what it showed. Use it for a choice that only acts or signals another program, so a stray line never opens a tab over the menu. The label still ends with ` …` while the script runs, and a script that fails (exits with a status other than 0, or is ended by a signal) is told in a notice at the bottom of the screen, such as `choice 'restart' of box 'menu' exited with code 3`. Since there is no output to place, such a choice takes no `redirect_output` or `append_output`, and runs `Immediate`: `Thread` and `Pty` are refused. Its `BOXMUX_BOX` is empty.

```yaml
choices:
  - id: restart
    content: Restart the web service
    output: none
    script: ['systemctl --user restart web']
```

### Choice Colors

Each entry can carry colors of its own, so a menu shows each item's priority or kind at a glance. They take the [color names](#color-names) the box colors take.

| Property | The entry | Default |
|----------|-----------|---------|
| `fg_color` | Text, when the entry is not selected | the box's `menu_fg_color` |
| `bg_color` | Background, when the entry is not selected | the box's `menu_bg_color` |
| `selected_fg_color` | Text, while it is the selected entry (marked `►`) | the box's `selected_menu_fg_color` |
| `selected_bg_color` | Background, while it is the selected entry | the box's `selected_menu_bg_color` |

Each color the entry leaves out comes from the box for that state, so an entry without colors of its own looks as every entry of the box does. An entry's `fg_color` and `bg_color` are never used for the selected entry: give it `selected_fg_color` and `selected_bg_color` too, or it is drawn in the box's selected-entry colors when selected, which keeps the selection visible. The entry under the mouse pointer is drawn in the box's hover colors (`highlighted_menu_fg_color`, `highlighted_menu_bg_color`), whatever its own. SGR color sequences in the entry's `content` still color the text they cover.

```yaml
choices:
  - id: outage
    content: 'Database is down'
    fg_color: bright_red
    selected_fg_color: black
    selected_bg_color: bright_red
  - id: review
    content: 'Review the release notes'
    fg_color: yellow
    selected_fg_color: black
    selected_bg_color: yellow
  - id: docs
    content: 'Read the guide'
```

To change an entry's colors on a running interface, replace its box over the control socket with `replace_box`, as for its label: see [Replace a menu when its entries change](live-control-panel.md#replace-a-menu-when-its-entries-change).

### Confirmation

A choice with `confirm` asks before its script runs. Activating it (Enter, a click or a hot key) opens a window over the layout, centered on the screen and drawn in the theme's colors, with the choice's label in its top border, the `text` wrapped to the window, and a button for each answer. The script runs only when an answer other than the one that cancels is chosen, and gets that answer's `id` in the environment variable `BOXMUX_OPTION`. A choice that is still running is not asked about again.

| Property | Type | Required | Default | Description |
|----------|------|----------|---------|-------------|
| `text` | `string` | Yes | - | The question. It may hold several lines and SGR colors; long lines wrap. |
| `options` | `array` | No | Yes (`yes`) and Cancel (`cancel`) | The answers, in the order their buttons are shown. Each has an `id`, unique in the list, and a `content`, the button's label (default: the `id`). |
| `cancel` | `string` | No | `cancel`, when `options` is left out | The `id` of the answer that cancels. Only with `options`; with no `cancel`, no answer cancels, and Escape still does. At least one answer must not cancel. |

While the window is open it takes the keyboard and the mouse:

- Left and Right (or Up and Down, Tab and Shift+Tab) move between the answers; the first is marked when the window opens.
- Enter or Space chooses the marked answer; a click chooses the answer clicked.
- Escape, or a click outside the window, cancels.

The window closes, running nothing, when its choice leaves the shown layout: the layout is switched, or the box is replaced or removed over the control socket, unless the box it is replaced with asks the same question.

```yaml
choices:
  - id: restart
    content: Restart the web service
    script: [systemctl restart web]
    confirm:
      text: Restart the web service? Visitors see errors while it starts.

  - id: deploy
    content: Deploy release 2.4
    script: ['./deploy.sh 2.4 "$BOXMUX_OPTION"']
    confirm:
      text: Where does release 2.4 go?
      options:
        - {id: staging, content: Staging}
        - {id: production, content: Production}
        - {id: cancel, content: Not now}
      cancel: cancel
```

### Copy Choices

A choice with `copy` puts text on the clipboard when it is activated, so a command shown in a menu is one press away from being pasted elsewhere:

```yaml
choices:
  - id: run-tests
    content: 'cargo test --workspace'
    copy: true                       # copies "cargo test --workspace"
  - id: show-log
    content: 'Copy the log command'
    copy: 'journalctl -u myapp -n 50' # copies this text
```

BoxMux writes the text to the terminal as `ESC ] 52 ; c ; <base64> ST`, the text encoded as UTF-8 exactly as written, with no newline added, and shows a notice such as `copied "cargo test --workspace"`; text of several lines is shown as `copied 3 lines`. The terminal puts it on the system clipboard (see [Troubleshooting](troubleshooting.md#copy-to-clipboard-does-nothing)). A copy that cannot be written is shown as an error notice.

A copy choice runs nothing: `copy` together with `script` is a configuration error, as are `copy: false` and an empty `copy`, or `copy: true` on a choice whose label shows nothing.

### Choice Example

```yaml
choices:
  - id: deploy
    content: 'Deploy Application'
    script:
      - echo 'Starting deployment...'
      - ./deploy.sh
    execution_mode: Thread
    redirect_output: status
    append_output: true

  - id: check_status
    content: 'Check Status'
    script:
      - systemctl status myapp
    redirect_output: status
```

## Script Configuration

### Script Format

A script is either a single string or a list of strings:

```yaml
# A list: one command per element
- id: time
  position: {x1: 0%, y1: 0%, x2: 50%, y2: 100%}
  script:
    - echo 'Current time:'
    - date

# A single string: kept exactly as written, including indentation and blank lines
- id: log_sizes
  position: {x1: 50%, y1: 0%, x2: 100%, y2: 100%}
  script: |
    for f in *.log; do
      wc -l "$f"
    done
```

The elements of a list are joined with newlines and run as one script, in one shell process. The script runs in the shell set by `app.shell`, in the directory boxmux was started from. The files listed in `app.libs` are sourced first. Standard output and standard error are both shown.

Every script gets two extra environment variables: `BOXMUX_SOCKET`, the name of the control socket, and `BOXMUX_BOX`, the id of the box that shows the output (empty when the output is shown nowhere: app and layout `on_keypress` handlers, and choices with `output: none`). A script can use them to call `boxmux` control commands, such as `boxmux replace_box_content`.

### Execution Modes

| `execution_mode` | Behaviour |
|------------------|-----------|
| `Immediate` (default) | Runs in the background. The output is shown when the script finishes. |
| `Thread` | Runs in the background. The output is shown line by line as it arrives. |
| `Pty` | Runs in a pseudo-terminal shown live in the box. See [PTY Configuration](#pty-configuration). |

A script that exits with a non-zero status puts its tab in the error state, which shows the error colors (a red border by default).

### Running on a Schedule

| Property | Description |
|----------|-------------|
| `refresh_interval` | Milliseconds between runs. Inherited from the nearest enclosing box, else from the layout. |

A box script runs once when its layout is first shown. With a `refresh_interval`, it runs again at that interval while its layout is shown; while another layout is shown it waits, and when its layout is shown again it runs right away if an interval passed. A run that is still in progress is not started a second time; the missed intervals are skipped.

`refresh_interval` needs a `script`, a `plugin_component` (which is then redrawn at that interval), or child boxes that inherit it. A box with `execution_mode: Pty` cannot set `refresh_interval`; an inherited interval does not apply to it.

### Output Settings

| Property | Description |
|----------|-------------|
| `redirect_output` | Show the output in another box, in a tab labelled with this box's title (or id). |
| `append_output` | Add each run's output after the previous output. |
| `save_in_file` | After each run, write the output (without colors) to this file. The file is overwritten. A relative path is relative to the YAML file. |
| `auto_scroll_bottom` | Keep the view at the bottom as output arrives. |

```yaml
- id: clock
  title: Clock
  position: {x1: 0%, y1: 0%, x2: 50%, y2: 30%}
  refresh_interval: 1000
  script:
    - date '+%H:%M:%S'

- id: build_log
  title: Build
  position: {x1: 50%, y1: 0%, x2: 100%, y2: 100%}
  execution_mode: Thread
  auto_scroll_bottom: true
  save_in_file: build.log
  script:
    - cargo build 2>&1
```

## PTY Configuration

`execution_mode: Pty` runs the script in a pseudo-terminal. Interactive programs such as `htop`, `vim` or a shell work in the box.

```yaml
- id: monitor
  title: 'System Monitor'
  position: {x1: 0%, y1: 0%, x2: 100%, y2: 100%}
  execution_mode: Pty
  tab_order: 1
  script:
    - htop
```

- The terminal is the inside of the border and follows the box's size. Lines are wrapped again at its new width, and no text is cut.
- While the box has focus, every key except Ctrl+] goes to the program. This includes Tab, Shift+Tab and `q`. Ctrl+] takes the focus out of the terminal and runs what `hot_keys` and `on_keypress` bind to `Ctrl+]`; see [Leaving a terminal](pty-features.md#leaving-a-terminal).
- Mouse events go to the program only when it turned on mouse reporting.
- A title the program sets becomes the tab label.
- When the program ends with status 0, or is stopped, the border turns yellow. A failure shows the error colors.

A choice can also use `execution_mode: Pty`; its terminal opens, and is shown, in a tab of the box or of its `redirect_output` box when the choice starts.

```yaml
choices:
  - id: edit_config
    content: 'Edit Configuration'
    execution_mode: Pty
    script:
      - vim config.yaml
```

## Text Fields

`text_field` makes a box a field to write in, over as many lines as it takes. When the text is sent, a script gets it:

```yaml
- id: note
  title: Your answer
  position: {x1: 0%, y1: 50%, x2: 100%, y2: 100%}
  tab_order: 1
  text_field:
    placeholder: Write your answer here
    draft: drafts/answer.txt
    script:
      - ./send-answer
```

| Property | Type | Required | Default | Description |
|----------|------|----------|---------|-------------|
| `script` | `string` or `array[string]` | Yes | - | What the text is sent to. It reads the text on its standard input. |
| `submit_key` | `string` | No | `Enter` | The key that sends the text, named as in [Key Names](#key-names). With another key, such as `Ctrl+s`, Enter starts a new line. |
| `draft` | `string` | No | - | A file the text is kept in as it is typed. A relative path is relative to the configuration file's folder. |
| `placeholder` | `string` | No | - | What the empty field shows. |

- **Sending.** The script gets the text whole, as UTF-8, its lines ended by newlines and no newline added at the end. It runs in the background, with no tab. While it runs the text is dimmed and cannot be edited. When it ends with status 0, the field is emptied. When it fails, the text stays, and a notice shows the last line the script printed. A blank text is not sent.
- **The draft** is written before the text typed is shown, so it is there after BoxMux ends, however it ends, and is read when the box is next shown. Only its owner can read it. It is removed once the text is sent. A draft that cannot be read shows an error, and the field takes no text, so the draft is never written over. Two fields open on one draft write over each other.
- A box with a `text_field` has no `content`, `file`, `choices`, `script`, generated content or `children`.
- Other programs read, set and send the text over the [control socket](api.md#query-text-field).
- In PowerShell, read the text with `[Console]::In.ReadToEnd()`.

See [Writing text](interactive-ui.md#writing-text) for the keys.

## Keyboard Configuration

### Hot Keys

`app.hot_keys` maps a key name to a choice id. Pressing the key runs that choice, as if it were selected and Enter pressed. The choice must exist (this is checked at load) and must be in the layout that is shown; otherwise a notice says so.

```yaml
app:
  hot_keys:
    F1: build
    Ctrl+t: test
  layouts:
    - id: main
      children:
        - id: actions
          title: Actions
          position: {x1: 0%, y1: 0%, x2: 40%, y2: 100%}
          choices:
            - id: build
              content: 'Build [F1]'
              script: ['cargo build']
            - id: test
              content: 'Test [Ctrl+t]'
              script: ['cargo test']
```

### Key Handlers

`on_keypress` maps a key name to script lines. It can be set on the app, on a layout and on a box.

- App handlers run on every layout. Layout handlers run while their layout is shown. Their output is not shown; a failure appears as a notice.
- Box handlers run while the box has focus and its visible tab is not a menu. Their output opens in a tab named after the key, in the box or in its `redirect_output` box.

```yaml
on_keypress:
  r:
    - echo 'Refreshing...'
    - date
  Ctrl+l:
    - clear-logs.sh
```

All matching bindings run, at every level. They run in addition to what boxmux itself does with the key. The exception is `q` without modifiers, which always quits. A focused box showing a live terminal receives the keys instead, so no bindings run.

### Key Names

| Key | Name |
|-----|------|
| Letters, digits, symbols | The character itself: `a`, `A`, `5`, `?` |
| Space | `Space` |
| Special keys | `Enter`, `Tab`, `Shift+Tab`, `Backspace`, `Delete`, `Insert`, `Esc`, `Home`, `End`, `PageUp`, `PageDown`, `Up`, `Down`, `Left`, `Right` |
| Function keys | `F1`, `F2`, and so on |
| Modifiers | `Ctrl+`, `Alt+`, `Cmd+`, `Shift+` before the key: `Ctrl+r`, `Alt+x`, `Shift+Up` |

Modifier names and special key names are matched without regard to case, and modifiers may be given in any order. A single character must match exactly: `a` and `A` are different keys. Shift is part of the character for printable keys, so write `A`, not `Shift+a`.

## Focus and Navigation

| Property | Description |
|----------|-------------|
| `tab_order` | Position in the Tab order (an integer). Boxes with equal values follow the order they appear in the file. |
| `next_focus_id` | Box that Tab moves to from this box. It must be in the same layout. |
| `selected` | The box that has focus when the layout is first shown. At most one per layout. |

Tab moves the focus to the next box in `tab_order`, wrapping around. Shift+Tab moves backwards and does not follow `next_focus_id`. Boxes without `tab_order` are skipped by Tab, but can still be focused with a click or through `next_focus_id`. Without `selected`, the box with the lowest `tab_order` starts with the focus.

## Overflow and Scrolling

`overflow_behavior` decides what happens to content larger than the box:

| Value | Behaviour |
|-------|-----------|
| `scroll` (default) | Content scrolls in both directions. Scrollbars appear on the border. |
| `wrap` | Long lines break into several rows; rows scroll vertically. A wrapped menu entry continues under its label. |
| `truncate` | Content is cut off, and a cut line ends with `…`. No scrolling. |

`vertical_scroll` and `horizontal_scroll` set the starting scroll position in percent. `auto_scroll_bottom: true` keeps the newest output in view. Terminals always follow their output.

```yaml
- id: notes
  position: {x1: 10%, y1: 10%, x2: 50%, y2: 90%}
  overflow_behavior: wrap
  content: |
    This long line breaks at the box edge instead of needing horizontal scrolling.
```

## Padding and Alignment

`padding` sets the empty cells, per side, between a box's border and its text, menu, chart, table or plugin output:

| Side | Default | |
|------|---------|---|
| `top` | `0` | Empty rows under the top border |
| `bottom` | `0` | Empty rows above the bottom border |
| `left` | `1` | Empty columns after the left border |
| `right` | `1` | Empty columns before the right border |

Each side is a number of cells, 0 or more. A side the box leaves out comes from the nearest enclosing box that sets it, else from the layout, else its default, so `padding: {left: 0}` changes only the left side. A terminal fills the whole inside of its border whatever the padding. When the padding leaves no cell inside the border, the box shows its border and title only.

`content_align` decides where text that fits in the padded area goes:

| Value | Behaviour |
|-------|-----------|
| `center` (default) | Centered in each direction that has room. Text shorter than its box sits below empty rows. |
| `top_left` | From the top-left corner of the padded area. |

In a direction the text does not fit, it starts at the edge of the padded area either way. Menus, charts, tables and plugin output always start at the top-left corner of the padded area.

With `content_align: top_left` and `padding: {top: 0}`, a box's first line sits on the row under its top border, so a stack of boxes in a small terminal loses no rows:

```yaml
- id: panel
  content_align: top_left
  padding: {top: 0}
  children:
    - id: status
      position: {x1: 0%, y1: "0", x2: 100%, y2: "5"}
      content: "first line, on row 1"
```

Tabs stay in the top border and the scrollbars on the right and bottom borders; what each tab shows is drawn in the padded area, and the scrollbars measure how much of the content the padded area shows. A click on the padding is a click on the box, not on its content or a menu entry.

## Text Width

BoxMux measures text in terminal columns, the same way everywhere: wrapping, cutting with `…`, centering, titles, tabs, menu entries, tables, charts, terminal boxes and redrawing.

Text is laid out in grapheme clusters, what a reader takes for one character: a letter with its accents, an emoji with its variation selector or skin tone, emoji joined into one, a flag. A cluster takes the columns Unicode's East Asian Width and emoji presentation give it:

| Text | Columns | Examples |
|------|---------|----------|
| CJK and other wide or fullwidth characters | 2 | `日本`, `한`, `Ａ` |
| Emoji shown as emoji, with or without a variation selector | 2 | `🌅`, `☀️`, `👍🏽`, `🇩🇪` |
| East Asian *ambiguous* characters | 1 | `→`, `·`, `×`, `…`, `►`, `─` |
| Combining marks, variation selectors, joiners | 0, part of the cluster before them | the accent of `é` written as `e` + U+0301 |
| Everything else | 1 | `a`, `é`, `☀` |

A cluster never takes more than two columns.

Ambiguous characters take one column, as they do in Western terminal setups. A terminal set to draw them two columns wide (a CJK locale, WezTerm's `treat_east_asian_ambiguous_width_as_wide = true`) shows lines holding them shifted; set it to draw them narrow.

Terminals do not all agree on emoji widths: some draw `☀️` in one column (WezTerm's default `unicode_version = 9`), and terminals with old Unicode tables draw some emoji in one column. BoxMux blanks both columns of a two-column cluster before drawing it and places the cursor after it itself, so in such a terminal the emoji is followed by a blank and nothing after it moves.

## Color Reference

### Color Names

| Name | Terminal color |
|------|----------------|
| `default` | The terminal's default color |
| `black`, `red`, `green`, `yellow`, `blue`, `magenta`, `cyan`, `white` | ANSI colors 0-7 |
| `bright_black`, `bright_red`, `bright_green`, `bright_yellow`, `bright_blue`, `bright_magenta`, `bright_cyan`, `bright_white` | ANSI colors 8-15 |

Names are lower case. Any other value is a load error. These colors come from the terminal's palette, so they look different in different terminal themes.

### Color Settings

Boxes and layouts accept the same color settings:

| Element | Normal | Focused box | Under the mouse pointer | Error | Error and focused |
|---------|--------|-------------|-------------------------|-------|-------------------|
| Text | `fg_color` | `selected_fg_color` | `highlighted_fg_color` | `error_fg_color` | `error_selected_fg_color` |
| Background | `bg_color` | `selected_bg_color` | `highlighted_bg_color` | `error_bg_color` | `error_selected_bg_color` |
| Border | `border_color` | `selected_border_color` | `highlighted_border_color` | `error_border_color` | `error_selected_border_color` |
| Title text | `title_fg_color` | `selected_title_fg_color` | `highlighted_title_fg_color` | `error_title_fg_color` | `error_selected_title_fg_color` |
| Title background | `title_bg_color` | `selected_title_bg_color` | `highlighted_title_bg_color` | `error_title_bg_color` | `error_selected_title_bg_color` |

Menu entries have their own settings: `menu_fg_color` and `menu_bg_color` for entries, `selected_menu_fg_color` and `selected_menu_bg_color` for the selected entry (the one Enter runs), and `highlighted_menu_fg_color` and `highlighted_menu_bg_color` for the entry under the mouse pointer. A choice can set its own `fg_color`, `bg_color`, `selected_fg_color` and `selected_bg_color`, which win over the box's for that entry: see [Choice Colors](#choice-colors).

A box is in the error state when its visible tab's last run failed.

Each setting is looked up on the box, then on the enclosing boxes from the nearest out, then on the layout. When nothing sets it, the [theme](styling/theme.md) supplies the color. Every color setting is optional. [Visual Themes](styling/theme.md) describes the theme colors and how the state settings fall back.

```yaml
- id: status
  position: {x1: 0%, y1: 0%, x2: 100%, y2: 20%}
  fg_color: bright_white
  bg_color: blue
  border_color: cyan
  selected_border_color: bright_yellow
  error_border_color: magenta
  script: [./check.sh]
```

## Chart Configuration

| Property | Type | Description |
|----------|------|-------------|
| `chart_type` | `string` | `bar`, `line`, `histogram`, `pie` or `scatter`. |
| `chart_data` | `string` | One data point per line. Without it, the output of the box's `script` is the data. |

Each data line is `label,value`, `label:value` or `label value`. Empty lines and lines starting with `#` are skipped, as are lines whose value is not a number. A chart needs `chart_data` or a `script`. The chart fills the box. The area inside the border and margins must be at least 20 columns by 5 rows; a smaller box shows `too small`.

```yaml
- id: sales
  title: 'Weekly Sales'
  position: {x1: 0%, y1: 0%, x2: 50%, y2: 50%}
  chart_type: bar
  chart_data: |
    Mon,45
    Tue,67
    Wed,23

- id: disk
  title: 'Disk Use (%)'
  position: {x1: 50%, y1: 0%, x2: 100%, y2: 50%}
  chart_type: bar
  refresh_interval: 60000
  script: |
    df -P | tail -n +2 | awk '{gsub("%", "", $5); print $6 "," $5}'
```

## Table Configuration

| Property | Type | Description |
|----------|------|-------------|
| `table_data` | `string` | CSV whose first line is the header row, or a JSON array of objects. Without it, the output of the box's `script` is the data. |
| `table_config` | `object` | How the table is sorted, filtered, paged and drawn. |

`table_config` accepts these keys; any other key is a load error:

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `show_headers` | `boolean` | `true` | Show the header row. |
| `sort_column` | `string` | - | Header of the column to sort by. |
| `sort_ascending` | `boolean` | `true` | Sort direction. |
| `filters` | `object` | - | Column header to text. Only rows whose value in that column equals the text, ignoring case, are shown. |
| `border_style` | `string` | `single` | `none`, `single`, `double`, `rounded` or `thick`. |
| `zebra_striping` | `boolean` | `false` | Alternate the row style. |
| `max_column_width` | `integer` | `30` | Widest a column may be. |
| `show_row_numbers` | `boolean` | `false` | Number the rows. |
| `page_size` | `integer` | - | Rows per page. Without it, the table is not paged. |
| `current_page` | `integer` | `0` | Page shown; `0` is the first page. |
| `show_page_info` | `boolean` | `false` | Show the page number under the table. |

A table needs `table_data` or a `script`.

```yaml
- id: services
  title: Services
  position: {x1: 0%, y1: 50%, x2: 100%, y2: 100%}
  table_data: |
    Service,Status,CPU
    nginx,running,2.5
    mysql,running,15.2
    redis,stopped,0.0
  table_config:
    sort_column: CPU
    sort_ascending: false
    border_style: rounded
    zebra_striping: true
```

A box shows only one kind of generated content. Setting more than one of `plugin_component`, `chart_type` and `table_data`/`table_config` on the same box is a load error.

## Plugin Configuration

Plugins are shared libraries that draw the content of boxes. List them under `app.plugins`. A relative path is relative to the YAML file. A path without an extension is expanded to `libNAME.so`, `libNAME.dylib` or `NAME.dll`, depending on the platform.

| Property | Type | Description |
|----------|------|-------------|
| `plugin_component` | `string` | Name of a component a loaded plugin offers. |
| `plugin_config` | `object` | Passed to the plugin as JSON. |

```yaml
app:
  plugins:
    # Built with: cargo build --release --manifest-path examples/plugins/gauge/Cargo.toml
    - path: examples/plugins/gauge/target/release/boxmux_gauge
  layouts:
    - id: main
      children:
        - id: gauges
          title: Gauges
          position: {x1: 0%, y1: 0%, x2: 60%, y2: 40%}
          plugin_component: gauge
          plugin_config:
            gauges:
              - {label: CPU, value: 42}
              - {label: Memory, value: 6.1, max: 16}
```

boxmux refuses to start if a plugin cannot be loaded, if two plugins offer the same component, or if a box uses a component no plugin offers. Plugins run inside the boxmux process with its permissions; there is no sandbox. With `refresh_interval`, a plugin box is redrawn at that interval. See [Plugin System](plugin-system.md) for how to write a plugin.

## Layering

`z_index` orders sibling boxes that overlap: higher values are drawn on top. Boxes with equal values are drawn in file order, so later boxes are on top. Child boxes are always drawn on top of their parent.

```yaml
- id: background
  position: {x1: 0%, y1: 0%, x2: 100%, y2: 100%}
  z_index: 1
  content: 'Background'

- id: popup
  position: {x1: 25%, y1: 25%, x2: 75%, y2: 75%}
  z_index: 5
  content: 'On top'
```

## Mouse and Clipboard

The mouse and clipboard need no configuration. In a [text field](#text-fields), a press puts the cursor and a drag selects text to replace.

- Click a box to focus it, a choice label to run it as the button comes up, a tab to show it, and `×` to close a tab.
- Drag a box's top border to move it, and its bottom-right corner (`⋱`) to resize it. The new position is written back to the YAML file. Comments are kept, and each edge keeps its unit (percent or cells). Start boxmux with `--lock` to turn moving and resizing off; the file is then never written.
- Click a scrollbar track to jump, drag the knob to scroll, or use the mouse wheel (3 lines per step).
- Drag over text to select it; letting go copies it. See [Selecting and copying text](interactive-ui.md#selecting-and-copying-text).
- Ctrl+C (or Cmd+C) copies the selected text, or else the text of the focused box's visible tab, to the clipboard, using the OSC 52 escape sequence. When the focused box shows a live terminal, Ctrl+C goes to the program instead.
- Ctrl+L draws the whole screen again. When the focused box shows a live terminal, Ctrl+L goes to the program instead.

## Variable System

Any string value can use `${NAME}` and `${NAME:default}`. Values are looked up in the box's `variables`, then the enclosing boxes' variables, the layout's, the app's, and finally the environment. When the name is defined nowhere, the default is used.

```yaml
app:
  variables:
    ENVIRONMENT: production
  layouts:
    - id: main
      children:
        - id: web
          variables:
            SERVICE: nginx
          title: '${SERVICE} (${ENVIRONMENT})'
          position: {x1: 0%, y1: 0%, x2: 100%, y2: 100%}
          script:
            - systemctl status ${SERVICE}
            - echo "User: ${USER:unknown}"
```

Substitution happens when the file is loaded, before validation. A reference to an undefined name without a default is left as written, and so is shell syntax such as `${i}`, `${X:-y}` or `${#list[@]}`. `$${` writes a literal `${`.

See the [Variable System Guide](variables.md) for the details.

## Validation

The file is checked when it is loaded. Any problem stops boxmux before the interface starts: the errors are printed and the exit code is non-zero.

A YAML syntax error names the file, line and column, and shows the line:

```text
boxmux: config.yaml:7:18: did not find expected ',' or '}' at line 7 column 18, while parsing a flow mapping at line 6 column 21
7 |           content: hi
  |                  ^
```

Other errors name the place in the file, with the layout and box ids along the way:

```text
boxmux: config.yaml: invalid configuration:
  app.layouts[0] ('main').children[0] ('logs').border_color: "purple" is not one of ["default","black","red",...]
  app.layouts[0] ('main').children[0] ('logs'): Additional properties are not allowed ('pty' was unexpected)
```

Besides the types and allowed values of every key, the loader checks:

- Layout ids, box ids and choice ids are unique across the file.
- At most one layout is `root`, and at most one box per layout is `selected`.
- `redirect_output` names an existing box, and `next_focus_id` names a box in the same layout.
- Every `hot_keys` entry names an existing choice.
- A choice with `redirect_output` has a `script`.
- A choice with `output: none` has a `script`, and no `redirect_output`, `append_output` or `execution_mode` other than `Immediate`.
- `refresh_interval` is at least 1, needs a `script`, a `plugin_component` or children, and is not set on a `Pty` box.
- Key names in `hot_keys` and `on_keypress` are valid key names (see [Key names](advanced-features.md#key-names)), and neither `q` nor, on Unix, `Ctrl+z` is bound.
- `min_width`/`min_height` are not larger than `max_width`/`max_height`.
- A chart has `chart_data` or a `script`, `chart_data` has a `chart_type`, and a table has `table_data` or a `script`.
- A box has at most one of `plugin_component`, `chart_type` and `table_data`/`table_config`.

## Examples

### Complete Configuration Example

```yaml
app:
  layouts:
    - id: main
      root: true
      title: 'System Dashboard'
      border_color: green
      title_fg_color: bright_yellow
      children:
        - id: header
          title: 'System Status'
          position: {x1: 0%, y1: 0%, x2: 100%, y2: 15%}
          content: 'System Dashboard v1.0'

        - id: sidebar
          title: Navigation
          position: {x1: 0%, y1: 15%, x2: 25%, y2: 85%}
          tab_order: 1
          choices:
            - id: memory
              content: 'Memory Usage'
              script:
                - free -h
              redirect_output: main_content
            - id: disk
              content: 'Disk Usage'
              script:
                - df -h
              redirect_output: main_content

        - id: main_content
          title: Output
          position: {x1: 25%, y1: 15%, x2: 100%, y2: 85%}
          tab_order: 2
          content: 'Select an option from the menu'

        - id: footer
          title: Clock
          position: {x1: 0%, y1: 85%, x2: 100%, y2: 100%}
          refresh_interval: 1000
          script:
            - date
```

### Minimal Configuration Example

```yaml
app:
  layouts:
    - id: simple
      children:
        - id: content
          position: {x1: 10%, y1: 10%, x2: 90%, y2: 90%}
          content: 'Hello, World!'
```

## Best Practices

1. **Use meaningful ids**: ids appear in error messages and are used by `redirect_output`, `hot_keys` and socket commands.
2. **Start small**: load a simple file first, then add boxes, so each load error points at what you just changed.
3. **Set colors at the layout level**: boxes inherit them, so one change restyles the whole layout.
4. **Choose refresh intervals with care**: a short interval starts a new process each time.
5. **Make failures visible**: a script that exits non-zero shows the error colors, so let your scripts fail when something is wrong.
6. **Comment your configuration**: comments are kept when boxmux saves moved or resized boxes.

## Common Patterns

### Dashboard Layout

```yaml
# Header + Sidebar + Main + Footer
children:
  - id: header
    position: {x1: 0%, y1: 0%, x2: 100%, y2: 10%}
  - id: sidebar
    position: {x1: 0%, y1: 10%, x2: 20%, y2: 90%}
  - id: main
    position: {x1: 20%, y1: 10%, x2: 100%, y2: 90%}
  - id: footer
    position: {x1: 0%, y1: 90%, x2: 100%, y2: 100%}
```

### Grid Layout

```yaml
# 2x2 grid
children:
  - id: top_left
    position: {x1: 0%, y1: 0%, x2: 50%, y2: 50%}
  - id: top_right
    position: {x1: 50%, y1: 0%, x2: 100%, y2: 50%}
  - id: bottom_left
    position: {x1: 0%, y1: 50%, x2: 50%, y2: 100%}
  - id: bottom_right
    position: {x1: 50%, y1: 50%, x2: 100%, y2: 100%}
```

### Modal/Dialog Pattern

```yaml
# Centered box drawn above the others
- id: modal
  position: {x1: 25%, y1: 25%, x2: 75%, y2: 75%}
  z_index: 10
  bg_color: white
  fg_color: black
  border_color: red
  content: 'Are you sure?'
```
