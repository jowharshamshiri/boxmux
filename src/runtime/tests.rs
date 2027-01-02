//! The runtime driven end to end without a terminal: configuration in, terminal events in,
//! frames out. Scripts run as real processes.

use super::display::MemoryDisplay;
use super::event::Event;
use super::Runtime;
use crate::model::app::{load_app_from_str, AppContext};
use crate::tests::HANG_BOUND;
use crate::Config;
use crossterm::event::{
    Event as TermEvent, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use std::time::{Duration, Instant};

fn runtime(yaml: &str, cols: u16, rows: u16) -> Runtime<MemoryDisplay> {
    let app = load_app_from_str(yaml, "test.yaml").expect("test configuration loads");
    let ctx = AppContext::new(app, Config::new(1, false, false).unwrap());
    let (sender, events) = crossbeam_channel::unbounded();
    let mut runtime = Runtime::new(ctx, MemoryDisplay::new(cols, rows), sender, events, None);
    runtime.activate_layout_runs();
    runtime.render();
    runtime
}

/// Handles events and ticks until `done` holds, failing as hung after the hang bound.
fn pump_until(
    runtime: &mut Runtime<MemoryDisplay>,
    what: &str,
    done: impl Fn(&Runtime<MemoryDisplay>) -> bool,
) {
    let deadline = Instant::now() + HANG_BOUND;
    loop {
        while let Ok(event) = runtime.events.recv_timeout(Duration::from_millis(5)) {
            runtime.handle(event);
        }
        runtime.tick(Instant::now());
        if runtime.dirty {
            runtime.render();
        }
        if done(runtime) {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "timed out waiting for {}; screen:\n{}",
            what,
            runtime.display.rows().join("\n")
        );
    }
}

fn screen_contains(runtime: &Runtime<MemoryDisplay>, text: &str) -> bool {
    runtime.display.rows().iter().any(|row| row.contains(text))
}

/// The cell where `text` starts on screen.
fn find(runtime: &Runtime<MemoryDisplay>, text: &str) -> (u16, u16) {
    runtime
        .display
        .rows()
        .iter()
        .enumerate()
        .find_map(|(y, row)| {
            row.find(text)
                .map(|byte| (row[..byte].chars().count() as u16, y as u16))
        })
        .unwrap_or_else(|| {
            panic!(
                "'{}' is not on screen:\n{}",
                text,
                runtime.display.rows().join("\n")
            )
        })
}

fn mouse(kind: MouseEventKind, column: u16, row: u16) -> Event {
    Event::Input(TermEvent::Mouse(MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }))
}

fn click(runtime: &mut Runtime<MemoryDisplay>, (x, y): (u16, u16)) {
    runtime.handle(mouse(MouseEventKind::Down(MouseButton::Left), x, y));
    runtime.handle(mouse(MouseEventKind::Up(MouseButton::Left), x, y));
    runtime.render();
}

fn key(code: KeyCode, modifiers: KeyModifiers) -> Event {
    Event::Input(TermEvent::Key(KeyEvent::new(code, modifiers)))
}

/// Writes `text` to standard error and exits with status 3, in the platform's default shell.
#[cfg(unix)]
const FAIL_LOUDLY: &str = "['echo broken >&2', 'exit 3']";
#[cfg(windows)]
const FAIL_LOUDLY: &str = "['[Console]::Error.WriteLine(\"broken\")', 'exit 3']";

/// Prints `started`, then waits on two child processes. Scripts and terminal programs that a
/// test needs running wait for 600 seconds, longer than any wait of a test ([`HANG_BOUND`]),
/// so only being stopped ends them while the test looks; the executor stops them when the
/// test ends.
#[cfg(unix)]
const LONG_RUNNING: &str = "['echo started', 'sleep 600 & sleep 600']";
#[cfg(windows)]
const LONG_RUNNING: &str = "['echo started', 'Start-Sleep 600']";

fn menu() -> String {
    MENU.replace("FAIL_LOUDLY", FAIL_LOUDLY)
}

const MENU: &str = r#"
app:
  layouts:
    - id: main
      root: true
      title: Menu test
      children:
        - id: menu
          title: Menu
          position: {x1: "0", y1: "0", x2: "39", y2: "9"}
          tab_order: 1
          choices:
            - id: greet
              content: Say hello
              script: ["echo 'hello from greet'"]
            - id: fail
              content: Fail loudly
              script: FAIL_LOUDLY
        - id: log
          title: Log
          position: {x1: "40", y1: "0", x2: "79", y2: "9"}
          tab_order: 2
          content: |
            line 1
            line 2
            line 3
            line 4
            line 5
            line 6
            line 7
            line 8
            line 9
            line 10
            line 11
            line 12
"#;

/// The text of the tab `stream_id` of `box_id`, once it exists.
fn tab_content(runtime: &Runtime<MemoryDisplay>, box_id: &str, stream_id: &str) -> Vec<String> {
    runtime
        .ctx
        .app
        .get_muxbox_by_id(box_id)
        .and_then(|b| b.streams.get(stream_id))
        .map(|s| s.content.clone())
        .unwrap_or_default()
}

#[test]
fn clicking_a_choice_runs_its_script_into_a_tab_shown_when_clicked() {
    let mut runtime = runtime(&menu(), 80, 12);
    let at = find(&runtime, "Say hello");
    click(&mut runtime, at);
    pump_until(&mut runtime, "the choice to finish", |r| {
        let menu = r.ctx.app.get_muxbox_by_id("menu").unwrap();
        !menu.choices_stream().unwrap().choices.as_ref().unwrap()[0].waiting
    });
    assert_eq!(
        tab_content(&runtime, "menu", "menu/choice:menu:greet"),
        vec!["hello from greet".to_string()]
    );
    let menu = runtime.ctx.app.get_muxbox_by_id("menu").unwrap();
    let choices = menu.choices_stream().unwrap().choices.as_ref().unwrap();
    assert!(choices[0].selected);
    assert!(
        screen_contains(&runtime, "Fail loudly"),
        "the menu stays in view"
    );

    // The output's tab, in the tab bar, shows it.
    let at = find(&runtime, "Say hello ×");
    click(&mut runtime, at);
    assert!(screen_contains(&runtime, "hello from greet"));
}

#[test]
fn clicking_beside_a_choice_does_not_run_it() {
    let mut runtime = runtime(&menu(), 80, 12);
    let (x, y) = find(&runtime, "Say hello");
    // Past the end of the label, inside the box.
    click(&mut runtime, (x + "Say hello".len() as u16 + 5, y));
    std::thread::sleep(Duration::from_millis(200));
    pump_until(&mut runtime, "a frame", |_| true);
    assert!(
        runtime.executor.runs().next().is_none(),
        "no run was started"
    );
    assert!(!screen_contains(&runtime, "hello from greet"));
}

#[test]
fn a_failing_choice_shows_its_error_output_in_error_colors() {
    let mut runtime = runtime(&menu(), 80, 12);
    let at = find(&runtime, "Fail loudly");
    click(&mut runtime, at);
    pump_until(&mut runtime, "the error output's tab", |r| {
        r.ctx
            .app
            .get_muxbox_by_id("menu")
            .and_then(|b| b.streams.get("menu/choice:menu:fail"))
            .is_some_and(|s| s.status.is_error())
    });
    let at = find(&runtime, "Fail loudly ×");
    click(&mut runtime, at);
    assert!(screen_contains(&runtime, "broken"));
    let menu = runtime.ctx.app.get_muxbox_by_id("menu").unwrap();
    assert!(menu.in_error_state(), "exit code 3 is shown as an error");
}

/// Prints nothing and exits with status 0.
#[cfg(unix)]
const SILENT: &str = "[':']";
#[cfg(windows)]
const SILENT: &str = "['$null = 0']";

/// Prints nothing and exits with status 4.
const SILENT_FAILURE: &str = "['exit 4']";

/// Waits a second, then prints `late output`.
#[cfg(unix)]
const LATE: &str = "['sleep 1', 'echo late output']";
#[cfg(windows)]
const LATE: &str = "['Start-Sleep 1', 'echo \"late output\"']";

/// A menu box whose first choice runs `script` in `mode`.
fn quiet_menu(script: &str, mode: &str) -> String {
    format!(
        r#"
app:
  layouts:
    - id: main
      root: true
      children:
        - id: menu
          title: Menu
          position: {{x1: "0", y1: "0", x2: "39", y2: "9"}}
          tab_order: 1
          choices:
            - id: quiet
              content: Write a file
              execution_mode: {mode}
              script: {script}
            - id: other
              content: Something else
"#
    )
}

/// The menu box's tabs and visible tab, with the screen as drawn.
fn menu_view(runtime: &Runtime<MemoryDisplay>) -> (Vec<String>, Option<String>, Vec<String>) {
    let menu = runtime.ctx.app.get_muxbox_by_id("menu").unwrap();
    (
        menu.get_tab_stream_ids(),
        menu.get_selected_stream().map(|s| s.id.clone()),
        runtime.display.rows(),
    )
}

fn choice_waiting(runtime: &Runtime<MemoryDisplay>) -> bool {
    runtime
        .ctx
        .app
        .get_muxbox_by_id("menu")
        .and_then(|b| b.choices_stream())
        .and_then(|s| s.choices.as_ref())
        .is_some_and(|choices| choices[0].waiting)
}

#[test]
fn a_choice_that_prints_nothing_opens_no_tab_and_leaves_the_view_as_it_was() {
    for mode in ["Immediate", "Thread"] {
        let mut runtime = runtime(&quiet_menu(SILENT, mode), 80, 12);
        let before = menu_view(&runtime);
        let at = find(&runtime, "Write a file");
        click(&mut runtime, at);
        assert!(choice_waiting(&runtime), "{mode}: the choice started");
        pump_until(&mut runtime, "the silent run to finish", |r| {
            !choice_waiting(r) && r.executor.runs().next().is_none()
        });
        assert_eq!(
            menu_view(&runtime),
            before,
            "{mode}: the box keeps its tabs, its visible tab and its screen"
        );
        assert!(
            runtime.notice.is_none(),
            "{mode}: a clean exit says nothing"
        );
    }
}

#[test]
fn a_choice_that_fails_silently_says_so_in_a_notice_and_opens_no_tab() {
    let mut runtime = runtime(&quiet_menu(SILENT_FAILURE, "Immediate"), 80, 12);
    let before = menu_view(&runtime);
    let at = find(&runtime, "Write a file");
    click(&mut runtime, at);
    pump_until(&mut runtime, "the failure notice", |r| {
        r.notice.as_ref().is_some_and(|n| n.is_error)
    });
    let notice = runtime.notice.as_ref().unwrap().text.clone();
    assert!(
        notice.contains("quiet") && notice.contains('4'),
        "the notice names the choice and its exit code: {notice}"
    );
    let (tabs, visible, _) = menu_view(&runtime);
    assert_eq!((tabs, visible), (before.0, before.1));
}

/// Prints a line to standard output and one to standard error, and exits with status 0.
#[cfg(unix)]
const CHATTY: &str = "['echo chatter', 'echo more chatter >&2']";
#[cfg(windows)]
const CHATTY: &str = "['echo chatter', '[Console]::Error.WriteLine(\"more chatter\")']";

/// The quiet menu, its first choice declaring `output: none`.
fn discarding_menu(script: &str) -> String {
    quiet_menu(script, "Immediate").replace(
        "              execution_mode: Immediate\n",
        "              execution_mode: Immediate\n              output: none\n",
    )
}

#[test]
fn a_choice_with_output_none_opens_no_tab_whatever_it_prints() {
    let mut runtime = runtime(&discarding_menu(CHATTY), 80, 12);
    let before = menu_view(&runtime);
    let at = find(&runtime, "Write a file");
    click(&mut runtime, at);
    assert!(choice_waiting(&runtime), "the choice started");
    assert!(
        screen_contains(&runtime, "Write a file …"),
        "the running choice is marked as any is"
    );
    pump_until(&mut runtime, "the chatty run to finish", |r| {
        !choice_waiting(r) && r.executor.runs().next().is_none()
    });
    assert_eq!(
        menu_view(&runtime),
        before,
        "the box keeps its tabs, its visible tab and its screen"
    );
    assert!(!screen_contains(&runtime, "chatter"));
    assert!(runtime.notice.is_none(), "a clean exit says nothing");
}

#[test]
fn a_choice_with_output_none_that_fails_says_so_in_a_notice_and_opens_no_tab() {
    let mut runtime = runtime(&discarding_menu(FAIL_LOUDLY), 80, 12);
    let before = menu_view(&runtime);
    let at = find(&runtime, "Write a file");
    click(&mut runtime, at);
    pump_until(&mut runtime, "the failure notice", |r| {
        r.notice.as_ref().is_some_and(|n| n.is_error)
    });
    let notice = runtime.notice.as_ref().unwrap().text.clone();
    assert_eq!(
        notice, "choice 'quiet' of box 'menu' exited with code 3",
        "the notice names the choice and how it ended"
    );
    pump_until(&mut runtime, "the run to be forgotten", |r| {
        !choice_waiting(r) && r.executor.runs().next().is_none()
    });
    let (tabs, visible, _) = menu_view(&runtime);
    assert_eq!((tabs, visible), (before.0, before.1));
    assert!(!screen_contains(&runtime, "broken"));
}

#[test]
fn a_choice_that_prints_late_opens_its_tab_then_without_taking_focus() {
    for mode in ["Immediate", "Thread"] {
        let mut runtime = runtime(&quiet_menu(LATE, mode), 80, 12);
        let before = menu_view(&runtime);
        let at = find(&runtime, "Write a file");
        click(&mut runtime, at);
        // While the script waits it has printed nothing, and no tab is open.
        let quiet_until = Instant::now() + Duration::from_millis(300);
        pump_until(&mut runtime, "a moment of the run", |_| {
            Instant::now() >= quiet_until
        });
        assert!(choice_waiting(&runtime), "{mode}: still running");
        let (tabs, visible, _) = menu_view(&runtime);
        assert_eq!(
            (tabs, visible),
            (before.0.clone(), before.1.clone()),
            "{mode}: no tab before output"
        );
        assert!(
            screen_contains(&runtime, "Write a file …"),
            "{mode}: the menu stays in view, marking the running choice"
        );

        pump_until(&mut runtime, "the late output's tab", |r| {
            menu_view(r).0.len() > before.0.len()
        });
        let (tabs, visible, _) = menu_view(&runtime);
        let output_tab = tabs.last().unwrap().clone();
        assert_eq!(output_tab, "menu/choice:menu:quiet");
        assert_eq!(visible, before.1, "{mode}: the new tab does not take focus");
        assert!(
            screen_contains(&runtime, "Something else"),
            "{mode}: the menu stays in view"
        );
        pump_until(&mut runtime, "the run to finish", |r| !choice_waiting(r));
        let menu = runtime.ctx.app.get_muxbox_by_id("menu").unwrap();
        assert_eq!(
            menu.streams[&output_tab].content,
            vec!["late output".to_string()],
            "{mode}: the tab holds the output"
        );
        assert_eq!(menu.get_selected_stream().map(|s| s.id.clone()), before.1);
    }
}

/// Prints `term up`, then waits.
#[cfg(unix)]
const TERMINAL_UP: &str = "['echo term up', 'sleep 600']";
#[cfg(windows)]
const TERMINAL_UP: &str = "['echo \"term up\"', 'Start-Sleep 600']";

#[test]
fn a_terminal_choice_opens_and_shows_its_terminal_when_started() {
    let mut runtime = runtime(&quiet_menu(TERMINAL_UP, "Pty"), 80, 12);
    let at = find(&runtime, "Write a file");
    click(&mut runtime, at);
    // A terminal is a session to type into: its tab is open and shown before it draws.
    let (tabs, visible, _) = menu_view(&runtime);
    assert_eq!(tabs, vec!["menu/choices", "menu/choice:menu:quiet"]);
    assert_eq!(visible.as_deref(), Some("menu/choice:menu:quiet"));
    pump_until(&mut runtime, "the terminal's output", |r| {
        screen_contains(r, "term up")
    });
}

/// Prints `pressed` when it gets the `p` key and nothing for `s`.
#[cfg(unix)]
const KEY_HANDLERS: &str = "{p: ['echo pressed'], s: [':']}";
#[cfg(windows)]
const KEY_HANDLERS: &str = "{p: ['echo pressed'], s: ['$null = 0']}";

#[test]
fn a_key_handler_opens_its_tab_only_when_it_prints_and_shows_it_then() {
    let yaml = format!(
        r#"
app:
  layouts:
    - id: main
      root: true
      children:
        - id: notes
          title: Notes
          position: {{x1: "0", y1: "0", x2: "39", y2: "9"}}
          tab_order: 1
          content: some notes
          on_keypress: {KEY_HANDLERS}
"#
    );
    let mut runtime = runtime(&yaml, 80, 12);
    runtime.handle(key(KeyCode::Tab, KeyModifiers::NONE));
    let tabs = |r: &Runtime<MemoryDisplay>| {
        r.ctx
            .app
            .get_muxbox_by_id("notes")
            .unwrap()
            .get_tab_stream_ids()
    };
    runtime.handle(key(KeyCode::Char('s'), KeyModifiers::NONE));
    pump_until(&mut runtime, "the silent handler to finish", |r| {
        r.executor.runs().next().is_none()
    });
    assert_eq!(
        tabs(&runtime),
        vec!["notes/content"],
        "nothing printed, no tab"
    );
    assert!(screen_contains(&runtime, "some notes"));

    runtime.handle(key(KeyCode::Char('p'), KeyModifiers::NONE));
    pump_until(&mut runtime, "the handler's output", |r| {
        screen_contains(r, "pressed")
    });
    assert_eq!(tabs(&runtime), vec!["notes/content", "notes/key:notes:p"]);
}

#[test]
fn enter_runs_the_choice_selected_with_the_arrow_keys() {
    let mut runtime = runtime(&menu(), 80, 12);
    runtime.handle(key(KeyCode::Down, KeyModifiers::NONE));
    runtime.handle(key(KeyCode::Enter, KeyModifiers::NONE));
    pump_until(&mut runtime, "the second choice's output", |r| {
        tab_content(r, "menu", "menu/choice:menu:fail") == vec!["broken".to_string()]
    });
}

#[test]
fn the_mouse_wheel_scrolls_the_box_under_the_pointer_by_lines() {
    let mut runtime = runtime(&menu(), 80, 12);
    assert!(screen_contains(&runtime, "line 1 "));
    let (x, y) = find(&runtime, "line 3");
    runtime.handle(mouse(MouseEventKind::ScrollDown, x, y));
    runtime.render();
    // The box shows 8 of 12 lines; one wheel step moves 3 lines.
    assert!(
        !screen_contains(&runtime, "line 3 "),
        "{}",
        runtime.display.rows().join("\n")
    );
    assert!(screen_contains(&runtime, "line 4 "));
    assert!(screen_contains(&runtime, "line 11"));
    runtime.handle(mouse(MouseEventKind::ScrollDown, x, y));
    runtime.render();
    assert!(
        screen_contains(&runtime, "line 12"),
        "scrolling stops at the last line"
    );
    assert!(screen_contains(&runtime, "line 5 "));
}

#[test]
fn tab_moves_the_focus_in_tab_order() {
    let mut runtime = runtime(&menu(), 80, 12);
    let focused = |r: &Runtime<MemoryDisplay>| {
        r.ctx
            .app
            .get_active_layout()
            .unwrap()
            .get_selected_muxboxes()
            .iter()
            .map(|b| b.id.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        focused(&runtime),
        vec!["menu"],
        "the lowest tab_order starts focused"
    );
    runtime.handle(key(KeyCode::Tab, KeyModifiers::NONE));
    assert_eq!(focused(&runtime), vec!["log"]);
    runtime.handle(key(KeyCode::BackTab, KeyModifiers::SHIFT));
    assert_eq!(focused(&runtime), vec!["menu"]);
}

fn focused(runtime: &Runtime<MemoryDisplay>) -> Vec<String> {
    runtime
        .ctx
        .app
        .get_active_layout()
        .unwrap()
        .get_selected_muxboxes()
        .iter()
        .map(|b| b.id.clone())
        .collect()
}

#[test]
fn the_escape_chord_moves_the_focus_from_a_terminal_to_the_next_box_and_tab_comes_back_to_stay() {
    let yaml = r#"
app:
  layouts:
    - id: main
      root: true
      children:
        - id: term
          position: {x1: "0", y1: "0", x2: "39", y2: "9"}
          tab_order: 1
          execution_mode: Pty
          script: [LONG_TERMINAL]
        - id: notes
          position: {x1: "40", y1: "0", x2: "79", y2: "9"}
          tab_order: 2
          content: notes
"#
    .replace("LONG_TERMINAL", LONG_TERMINAL);
    let mut runtime = runtime(&yaml, 80, 10);
    pump_until(&mut runtime, "the terminal to start", |r| {
        r.executor.runs().any(|(_, run)| run.pty().is_some())
    });
    assert_eq!(focused(&runtime), vec!["term"]);
    // Ctrl+], as the terminal input reader reports the GS character a terminal sends for it.
    runtime.handle(key(KeyCode::Char('5'), KeyModifiers::CONTROL));
    assert_eq!(focused(&runtime), vec!["notes"]);
    assert!(
        runtime
            .executor
            .runs()
            .any(|(_, run)| run.pty().is_some() && !run.stop_requested),
        "the terminal's program runs on"
    );
    runtime.handle(key(KeyCode::Tab, KeyModifiers::NONE));
    assert_eq!(focused(&runtime), vec!["term"]);
    // In the terminal, Tab and Shift+Tab are the program's.
    runtime.handle(key(KeyCode::Tab, KeyModifiers::NONE));
    runtime.handle(key(KeyCode::BackTab, KeyModifiers::SHIFT));
    assert_eq!(focused(&runtime), vec!["term"]);
}

#[test]
fn q_quits_but_q_with_a_modifier_does_not() {
    let mut runtime = runtime(&menu(), 80, 12);
    runtime.handle(key(KeyCode::Char('q'), KeyModifiers::CONTROL));
    runtime.handle(key(KeyCode::Char('q'), KeyModifiers::ALT));
    assert!(!runtime.quit);
    runtime.handle(key(KeyCode::Char('q'), KeyModifiers::NONE));
    assert!(runtime.quit);
}

#[test]
fn a_resize_lays_the_app_out_for_the_new_size() {
    let yaml = r#"
app:
  layouts:
    - id: main
      root: true
      children:
        - id: right
          title: Right half
          position: {x1: 50%, y1: 0%, x2: 100%, y2: 100%}
          content: here
"#;
    // The box covers the right half; its text is centered in it.
    let mut runtime = runtime(yaml, 40, 10);
    assert_eq!(find(&runtime, "here"), (28, 4));
    runtime.display.set_size(100, 20);
    runtime.handle(Event::Input(TermEvent::Resize(100, 20)));
    runtime.render();
    assert_eq!(runtime.display.rows().len(), 20);
    assert_eq!(find(&runtime, "here"), (73, 9));
}

/// The handlebar's arrangement: a box at the top, `needs` rows counted from the top, then one in
/// every row below it to the screen's bottom.
const HANDLEBAR: &str = r#"
app:
  layouts:
    - id: main
      root: true
      children:
        - id: needs
          title: Needs you
          position: {x1: "0%", y1: "0", x2: "100%", y2: "5"}
          content: "⟳ Refresh"
        - id: log
          title: Log
          position: {x1: "0%", y1: "6", x2: "100%", y2: "100%"}
          content: "11:40:04 a worker moved to a fresh worktree"
"#;

/// What is wrong with the handlebar on screen, Needs you six rows tall: row 0 holds Needs you's
/// top border and nothing else, and each box's bottom border is on its own last row, the log's
/// on the screen's last row.
fn handlebar_problems(rows: &[String]) -> Vec<String> {
    let last = rows.len() - 1;
    let edges = |y: usize| (rows[y].chars().next(), rows[y].chars().last());
    let mut problems = Vec::new();
    let mut expect = |y: usize, first: char, end: char, holds: &str| {
        if edges(y) != (Some(first), Some(end)) || !rows[y].contains(holds) {
            problems.push(format!("row {}: {:?}", y, rows[y]));
        }
    };
    expect(0, '┌', '┐', "Needs you");
    (1..5).for_each(|y| expect(y, '│', '│', ""));
    expect(5, '└', '⋱', "");
    expect(6, '┌', '┐', "Log");
    (7..last).for_each(|y| expect(y, '│', '│', ""));
    expect(last, '└', '⋱', "");
    problems
}

#[test]
fn each_frame_is_drawn_for_the_size_the_terminal_has_when_it_is_drawn() {
    // A terminal can change size without the runtime being told: one resized before boxmux
    // listens for resizes never says so. Each frame is still laid out for the terminal as it
    // is, every box's bottom border on its own last row.
    let mut runtime = runtime(HANDLEBAR, 55, 30);
    assert_eq!(
        handlebar_problems(&runtime.display.rows()),
        Vec::<String>::new()
    );
    for (cols, rows) in [(55, 26), (55, 20), (55, 33), (60, 26), (48, 9), (55, 26)] {
        runtime.display.set_size(cols, rows);
        runtime.render();
        let shown = runtime.display.rows();
        assert_eq!(shown.len(), usize::from(rows));
        assert_eq!(
            handlebar_problems(&shown),
            Vec::<String>::new(),
            "at {}x{}:\n{}",
            cols,
            rows,
            shown.join("\n")
        );
    }
}

#[test]
fn a_higher_z_index_box_is_drawn_over_an_overlapping_one() {
    let yaml = r#"
app:
  layouts:
    - id: main
      root: true
      children:
        - id: top
          position: {x1: "0", y1: "0", x2: "19", y2: "4"}
          z_index: 5
          content: TOPTOPTOP
        - id: bottom
          position: {x1: "0", y1: "0", x2: "19", y2: "4"}
          content: BOTTOMBOT
"#;
    let mut runtime = runtime(yaml, 30, 8);
    assert!(screen_contains(&runtime, "TOPTOPTOP"));
    assert!(!screen_contains(&runtime, "BOTTOMBOT"));
    // Clicks go to the box that is drawn on top.
    click(&mut runtime, (3, 1));
    let selected = runtime.ctx.app.get_muxbox_by_id("top").unwrap().selected;
    assert_eq!(selected, Some(true));
}

#[test]
fn a_refreshing_script_runs_at_start_and_again_each_interval() {
    let yaml = r#"
app:
  layouts:
    - id: main
      root: true
      children:
        - id: counter
          position: {x1: "0", y1: "0", x2: "39", y2: "9"}
          refresh_interval: 50
          append_output: true
          script: ['echo tick']
"#;
    let mut runtime = runtime(yaml, 40, 10);
    pump_until(&mut runtime, "three refreshes", |r| {
        r.ctx
            .app
            .get_muxbox_by_id("counter")
            .unwrap()
            .get_selected_stream()
            .is_some_and(|s| s.content.iter().filter(|l| l.as_str() == "tick").count() >= 3)
    });
}

#[test]
fn a_long_running_script_does_not_hold_up_other_boxes() {
    let yaml = r#"
app:
  layouts:
    - id: main
      root: true
      children:
        - id: streaming
          position: {x1: "0", y1: "0", x2: "39", y2: "4"}
          execution_mode: Thread
          script: ['echo slow-started', 'sleep 600']
        - id: waiting
          position: {x1: "0", y1: "5", x2: "39", y2: "9"}
          execution_mode: Immediate
          script: ['sleep 600']
        - id: counter
          position: {x1: "40", y1: "0", x2: "79", y2: "9"}
          refresh_interval: 50
          append_output: true
          script: ['echo tick']
"#;
    let mut runtime = runtime(yaml, 80, 10);
    pump_until(&mut runtime, "the other boxes to keep working", |r| {
        let ticks = r
            .ctx
            .app
            .get_muxbox_by_id("counter")
            .unwrap()
            .get_selected_stream()
            .is_some_and(|s| s.content.iter().filter(|l| l.as_str() == "tick").count() >= 3);
        ticks && screen_contains(r, "slow-started")
    });
    // Both slow scripts are still running while the counter refreshed and the streaming box
    // showed its first line.
    for box_id in ["streaming", "waiting"] {
        let origin = crate::model::stream::RunOrigin::BoxScript {
            box_id: box_id.into(),
        };
        assert!(
            runtime.executor.run_for_origin(&origin).is_some(),
            "box '{}' finished early",
            box_id
        );
    }
}

#[test]
fn a_box_without_refresh_interval_runs_its_script_once() {
    let yaml = r#"
app:
  layouts:
    - id: main
      root: true
      children:
        - id: once
          position: {x1: "0", y1: "0", x2: "39", y2: "9"}
          append_output: true
          script: ['echo ran']
"#;
    let mut runtime = runtime(yaml, 40, 10);
    pump_until(&mut runtime, "the first run", |r| screen_contains(r, "ran"));
    let started = Instant::now();
    while started.elapsed() < Duration::from_millis(300) {
        pump_until(&mut runtime, "a tick", |_| true);
    }
    let stream = runtime
        .ctx
        .app
        .get_muxbox_by_id("once")
        .unwrap()
        .get_selected_stream()
        .unwrap()
        .clone();
    assert_eq!(stream.content, vec!["ran"], "the script ran exactly once");
}

#[test]
fn quitting_stops_every_running_process() {
    let yaml = r#"
app:
  layouts:
    - id: main
      root: true
      children:
        - id: sleeper
          position: {x1: "0", y1: "0", x2: "39", y2: "9"}
          execution_mode: Thread
          script: LONG_RUNNING
"#
    .replace("LONG_RUNNING", LONG_RUNNING);
    let app = load_app_from_str(&yaml, "test.yaml").unwrap();
    let ctx = AppContext::new(app, Config::new(1, false, false).unwrap());
    let (sender, events) = crossbeam_channel::unbounded();
    let mut runtime = Runtime::new(
        ctx,
        MemoryDisplay::new(40, 10),
        sender.clone(),
        events,
        None,
    );
    runtime.activate_layout_runs();
    pump_until(&mut runtime, "the script to start", |r| {
        screen_contains(r, "started")
    });
    let pids: Vec<u32> = runtime.executor.runs().map(|(_, run)| run.pid()).collect();
    assert_eq!(pids.len(), 1);

    sender
        .send(key(KeyCode::Char('q'), KeyModifiers::NONE))
        .unwrap();
    runtime.run().expect("the loop ends on q");

    #[cfg(unix)]
    {
        // The script and both of its background children are killed and reaped: nothing is
        // left in the process group.
        let group = pids[0] as i32;
        let deadline = Instant::now() + HANG_BOUND;
        while unsafe { libc::kill(-group, 0) } == 0 {
            assert!(
                Instant::now() < deadline,
                "process group {} survived quitting",
                group
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

#[test]
fn every_shipped_layout_renders_at_any_screen_size() {
    let mut paths: Vec<std::path::PathBuf> = ["layouts", "examples"]
        .iter()
        .flat_map(|dir| std::fs::read_dir(dir).unwrap())
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "yaml"))
        .collect();
    paths.sort();
    for path in paths {
        let app = crate::load_app_from_yaml(&path).unwrap();
        for (cols, rows) in [(1, 1), (7, 3), (40, 12), (120, 40), (300, 90)] {
            let ctx = AppContext::new(app.clone(), Config::new(1, false, false).unwrap());
            let (sender, events) = crossbeam_channel::unbounded();
            // Scripts are not started: this checks drawing only.
            let mut runtime =
                Runtime::new(ctx, MemoryDisplay::new(cols, rows), sender, events, None);
            runtime.render();
            let screen = runtime.display.rows();
            assert_eq!(screen.len(), usize::from(rows), "{}", path.display());
            if std::env::var("BOXMUX_SHOW_LAYOUTS").is_ok() && cols == 120 {
                println!("=== {}\n{}", path.display(), screen.join("\n"));
            }
        }
    }
}

/// Prints an OSC 52 clipboard write of "hi" (base64 `aGk=`), then waits.
#[cfg(unix)]
const COPY_HI: &str = r#"["printf '\\033]52;c;aGk=\\007copied'", "sleep 600"]"#;
#[cfg(windows)]
const COPY_HI: &str =
    r#"["Write-Host -NoNewline \"$([char]27)]52;c;aGk=$([char]7)copied\"", "Start-Sleep 600"]"#;

#[test]
fn a_terminal_program_can_copy_to_the_clipboard() {
    let yaml = r#"
app:
  layouts:
    - id: main
      root: true
      children:
        - id: term
          position: {x1: "0", y1: "0", x2: "39", y2: "9"}
          execution_mode: Pty
          script: COPY_HI
"#
    .replace("COPY_HI", COPY_HI);
    let mut runtime = runtime(&yaml, 40, 10);
    pump_until(&mut runtime, "the copy", |r| r.display.clipboard.is_some());
    assert_eq!(runtime.display.clipboard.as_deref(), Some("hi"));
}

#[test]
fn a_copy_choice_copies_its_label_or_its_text_and_says_so() {
    let yaml = r#"
app:
  layouts:
    - id: main
      root: true
      children:
        - id: menu
          position: {x1: "0", y1: "0", x2: "59", y2: "9"}
          tab_order: 1
          choices:
            - id: label
              content: "\e[1mcargo test --workspace\e[0m"
              copy: true
            - id: text
              content: Copy the greeting
              copy: "echo 日本 ; ok"
"#;
    let mut runtime = runtime(yaml, 60, 12);
    let tabs = |r: &Runtime<MemoryDisplay>| {
        r.ctx
            .app
            .get_muxbox_by_id("menu")
            .unwrap()
            .get_tab_stream_ids()
    };
    let before = tabs(&runtime);
    runtime.handle(key(KeyCode::Enter, KeyModifiers::NONE));
    runtime.render();
    assert_eq!(
        runtime.display.clipboard.as_deref(),
        Some("cargo test --workspace")
    );
    assert!(
        screen_contains(&runtime, "copied \"cargo test --workspace\""),
        "{}",
        runtime.display.rows().join("\n")
    );
    let greeting = find(&runtime, "Copy the greeting");
    click(&mut runtime, greeting);
    assert_eq!(runtime.display.clipboard.as_deref(), Some("echo 日本 ; ok"));
    assert!(screen_contains(&runtime, "copied \"echo 日本 ; ok\""));
    assert!(
        runtime.executor.runs().next().is_none(),
        "a copy choice runs nothing"
    );
    assert_eq!(tabs(&runtime), before, "and opens no tab");
}

#[test]
fn a_terminal_program_s_clipboard_write_that_cannot_be_copied_is_reported() {
    let script = if cfg!(windows) {
        r#"["Write-Host -NoNewline \"$([char]27)]52;c;not*base64$([char]7)wrote\"", "Start-Sleep 5"]"#
    } else {
        r#"["printf '\\033]52;c;not*base64\\007wrote'", "sleep 5"]"#
    };
    let yaml = r#"
app:
  layouts:
    - id: main
      root: true
      children:
        - id: term
          position: {x1: "0", y1: "0", x2: "59", y2: "9"}
          execution_mode: Pty
          script: SCRIPT
"#
    .replace("SCRIPT", script);
    let mut runtime = runtime(&yaml, 60, 12);
    pump_until(&mut runtime, "the failure notice", |r| {
        r.notice.as_ref().is_some_and(|n| n.is_error)
    });
    assert_eq!(
        runtime.notice.as_ref().unwrap().text,
        "term cannot copy to the clipboard: its text is not base64"
    );
    assert_eq!(runtime.display.clipboard, None);
}

#[test]
fn a_script_that_cannot_start_is_reported() {
    for mode in ["Immediate", "Thread", "Pty"] {
        // A NUL byte cannot be passed to a process.
        let yaml = format!(
            r#"
app:
  layouts:
    - id: main
      root: true
      children:
        - id: broken
          position: {{x1: "0", y1: "0", x2: "39", y2: "9"}}
          execution_mode: {}
          script: ["echo \0 x"]
"#,
            mode
        );
        let mut runtime = runtime(&yaml, 40, 10);
        pump_until(&mut runtime, "the failure", |r| {
            r.notice.as_ref().is_some_and(|n| n.is_error)
                || r.ctx
                    .app
                    .get_muxbox_by_id("broken")
                    .unwrap()
                    .in_error_state()
        });
        let shown = runtime.display.rows().join("\n");
        let notice = runtime
            .notice
            .as_ref()
            .map(|n| n.text.clone())
            .unwrap_or_default();
        assert!(
            runtime
                .ctx
                .app
                .get_muxbox_by_id("broken")
                .unwrap()
                .in_error_state()
                || notice.contains("broken"),
            "{}: {}\n{}",
            mode,
            notice,
            shown
        );
    }
}

/// Pastes "hello" into a terminal program that turns bracketed paste on or off first, and
/// returns what the program read.
#[cfg(unix)]
fn paste_into_terminal(mode: char) -> String {
    let yaml = format!(
        r#"
app:
  layouts:
    - id: main
      root: true
      children:
        - id: term
          position: {{x1: "0", y1: "0", x2: "59", y2: "9"}}
          tab_order: 1
          execution_mode: Pty
          script:
            - printf '\033[?2004{}ready\n'
            - read -r line
            - printf 'got[%s]\n' "$line" | cat -v
            - sleep 600
"#,
        mode
    );
    let mut runtime = runtime(&yaml, 60, 10);
    pump_until(&mut runtime, "the program", |r| screen_contains(r, "ready"));
    runtime.handle(Event::Input(TermEvent::Paste("hello\r".to_string())));
    pump_until(&mut runtime, "the paste", |r| screen_contains(r, "got["));
    let rows = runtime.display.rows();
    rows.into_iter()
        .find(|row| row.contains("got["))
        .unwrap()
        .trim()
        .trim_matches('│')
        .trim()
        .to_string()
}

#[cfg(unix)]
#[test]
fn a_paste_is_bracketed_only_for_programs_that_asked() {
    let bracketed = paste_into_terminal('h');
    assert!(bracketed.contains("got[^[[200~hello]"), "{}", bracketed);
    let plain = paste_into_terminal('l');
    assert!(plain.contains("got[hello]"), "{}", plain);
}

use crate::socket::protocol::{ContentTarget, Notification, SocketFunction};

/// A file in the temporary directory that scripts append to, removed when dropped.
#[cfg(unix)]
struct RunLog(std::path::PathBuf);

#[cfg(unix)]
impl RunLog {
    fn new(name: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("boxmux-runlog-{}-{}", name, std::process::id()));
        let _ = std::fs::remove_file(&path);
        RunLog(path)
    }

    fn runs(&self) -> usize {
        std::fs::read_to_string(&self.0)
            .map(|text| text.lines().count())
            .unwrap_or(0)
    }
}

#[cfg(unix)]
impl Drop for RunLog {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[cfg(unix)]
#[test]
fn boxes_of_a_hidden_layout_do_not_refresh() {
    let log = RunLog::new("hidden");
    let yaml = format!(
        r#"
app:
  layouts:
    - id: main
      root: true
      children:
        - id: a
          position: {{x1: "0", y1: "0", x2: "39", y2: "9"}}
          content: main
    - id: other
      children:
        - id: b
          position: {{x1: "0", y1: "0", x2: "39", y2: "9"}}
          refresh_interval: 50
          script: ["echo x >> '{}'"]
"#,
        log.0.display()
    );
    let mut runtime = runtime(&yaml, 40, 10);
    // Nothing of the hidden layout runs at start.
    let start = Instant::now();
    pump_until(&mut runtime, "a moment", |_| {
        start.elapsed() > Duration::from_millis(300)
    });
    assert_eq!(log.runs(), 0);
    // Shown, it refreshes.
    assert!(
        runtime
            .handle_socket(SocketFunction::SwitchActiveLayout {
                layout_id: "other".into()
            })
            .ok
    );
    pump_until(&mut runtime, "refreshes", |_| log.runs() >= 2);
    // Hidden again, it stops.
    assert!(
        runtime
            .handle_socket(SocketFunction::SwitchActiveLayout {
                layout_id: "main".into()
            })
            .ok
    );
    pump_until(&mut runtime, "the last run", |r| {
        r.executor
            .run_for_origin(&crate::model::stream::RunOrigin::BoxScript { box_id: "b".into() })
            .is_none()
    });
    let hidden = log.runs();
    let start = Instant::now();
    pump_until(&mut runtime, "a moment", |_| {
        start.elapsed() > Duration::from_millis(300)
    });
    assert_eq!(log.runs(), hidden);
}

#[test]
fn replacing_a_script_keeps_the_other_tabs_and_starts_refreshing() {
    let yaml = r#"
app:
  layouts:
    - id: main
      root: true
      refresh_interval: 100
      children:
        - id: a
          position: {x1: "0", y1: "0", x2: "59", y2: "9"}
          content: static
"#;
    let mut runtime = runtime(yaml, 60, 10);
    let socket = runtime.handle_socket(SocketFunction::ReplaceBoxContent {
        box_id: "a".into(),
        content: "from socket".into(),
        success: true,
        target: ContentTarget::Socket,
    });
    assert!(socket.ok);
    let reply = runtime.handle_socket(SocketFunction::ReplaceBoxScript {
        box_id: "a".into(),
        script: vec!["echo replaced".into()],
    });
    assert!(reply.ok, "{:?}", reply.error);
    pump_until(&mut runtime, "the script output", |r| {
        screen_contains(r, "replaced")
    });
    let labels: Vec<String> = runtime
        .ctx
        .app
        .get_muxbox_by_id("a")
        .unwrap()
        .streams
        .values()
        .map(|s| s.label.clone())
        .collect();
    assert_eq!(labels, vec!["Content", "Socket", "Output"]);
    // The layout's refresh_interval applies to the new script.
    let refresh = runtime.refresh.get("a").expect("the script is scheduled");
    assert_eq!(refresh.interval, Some(Duration::from_millis(100)));
}

#[test]
fn refresh_control_names_what_is_wrong() {
    let yaml = r#"
app:
  layouts:
    - id: main
      root: true
      children:
        - id: once
          position: {x1: "0", y1: "0", x2: "39", y2: "4"}
          script: ["echo once"]
        - id: plain
          position: {x1: "0", y1: "5", x2: "39", y2: "9"}
          content: text
    - id: later
      children:
        - id: periodic
          position: {x1: "0", y1: "0", x2: "39", y2: "9"}
          refresh_interval: 1000
          script: ["echo periodic"]
"#;
    let mut runtime = runtime(yaml, 40, 10);
    let error = |reply: crate::socket::protocol::Reply| reply.error.unwrap_or_default();
    let stop = |id: &str| SocketFunction::StopBoxRefresh { box_id: id.into() };
    assert!(error(runtime.handle_socket(stop("missing"))).contains("there is no box 'missing'"));
    assert!(error(runtime.handle_socket(stop("plain"))).contains("has no script"));
    assert!(error(runtime.handle_socket(stop("once"))).contains("does not refresh"));
    // A box of a layout that was never shown can be paused before it is shown.
    assert!(runtime.handle_socket(stop("periodic")).ok);
    assert!(runtime.refresh["periodic"].paused);
    assert!(
        runtime
            .handle_socket(SocketFunction::StartBoxRefresh {
                box_id: "periodic".into()
            })
            .ok
    );
    assert!(!runtime.refresh["periodic"].paused);
}

#[test]
fn process_queries_refuse_tabs_without_a_process_and_invalid_signals() {
    let yaml = r#"
app:
  layouts:
    - id: main
      root: true
      children:
        - id: a
          position: {x1: "0", y1: "0", x2: "39", y2: "9"}
          content: text
"#;
    let mut runtime = runtime(yaml, 40, 10);
    let reply = runtime.handle_socket(SocketFunction::QueryPtyStatus { box_id: "a".into() });
    assert!(!reply.ok);
    assert!(reply.error.unwrap().contains("does not show a process"));
    for signal in [0, -9] {
        assert!(runtime
            .executor
            .signal(crate::model::stream::RunId(1), signal)
            .unwrap_err()
            .contains("not a signal number"));
    }
}

#[test]
fn a_box_added_over_the_socket_must_use_a_loaded_plugin() {
    let yaml = r#"
app:
  layouts:
    - id: main
      root: true
      children:
        - id: a
          position: {x1: "0", y1: "0", x2: "39", y2: "9"}
          content: text
"#;
    let mut runtime = runtime(yaml, 40, 10);
    let muxbox = r#"{"id": "g", "position": {"x1": "0", "y1": "0", "x2": "9", "y2": "9"}, "plugin_component": "gauge"}"#;
    let reply = runtime.handle_socket(SocketFunction::AddBox {
        layout_id: "main".into(),
        parent_id: None,
        muxbox: muxbox.parse().unwrap(),
    });
    assert!(!reply.ok);
    assert!(reply.error.unwrap().contains("plugin component 'gauge'"));
    assert!(runtime.ctx.app.get_muxbox_by_id("g").is_none());
}

/// A choice that prints, takes a moment — long enough for a program to replace its box meanwhile —, then prints again.
#[cfg(unix)]
const SLOW_CHOICE: &str = r#"["echo 'started'", "sleep 1", "echo 'done after the replace'"]"#;
#[cfg(windows)]
const SLOW_CHOICE: &str =
    r#"["Write-Output 'started'", "Start-Sleep 1", "Write-Output 'done after the replace'"]"#;

/// A box with the slow choice, as a program draws it and draws it again with `replace_box`.
fn slow_menu(title: &str) -> String {
    format!(
        r#"{{"id": "menu", "title": "{}", "position": {{"x1": "0", "y1": "0", "x2": "39", "y2": "9"}},
            "tab_order": 1, "choices": [{{"id": "slow", "content": "Take a moment", "execution_mode": "Thread", "script": {}}},
            {{"id": "other", "content": "Another", "script": ["echo other"]}}]}}"#,
        title, SLOW_CHOICE
    )
}

fn slow_waiting(runtime: &Runtime<MemoryDisplay>) -> bool {
    runtime
        .ctx
        .app
        .get_muxbox_by_id("menu")
        .and_then(|b| b.choices_stream())
        .and_then(|s| s.choices.as_ref())
        .and_then(|choices| choices.iter().find(|c| c.id == "slow"))
        .is_some_and(|c| c.waiting)
}

#[test]
fn replacing_a_box_keeps_the_runs_its_choices_started_and_their_output_reaches_the_replacement() {
    // A program redraws a menu — its title, its choices — while a choice the user pressed is under way: the
    // press is the user's act, not the box's definition, so it goes on, its tab and its waiting mark carried into
    // the replacement, and the rest of its output reaches it there.
    let yaml = format!(
        "app:\n  layouts:\n    - id: main\n      root: true\n      children:\n        - {}\n",
        slow_menu("Menu")
    );
    let mut runtime = runtime(&yaml, 40, 10);
    let at = find(&runtime, "Take a moment");
    click(&mut runtime, at);
    pump_until(&mut runtime, "the choice's first output", |r| {
        tab_content(r, "menu", "menu/choice:menu:slow") == vec!["started".to_string()]
    });
    assert!(slow_waiting(&runtime));

    let reply = runtime.handle_socket(SocketFunction::ReplaceBox {
        box_id: "menu".into(),
        new_box: slow_menu("Menu, redrawn").parse().unwrap(),
    });
    assert!(reply.ok, "{:?}", reply.error);
    assert_eq!(
        runtime
            .ctx
            .app
            .get_muxbox_by_id("menu")
            .unwrap()
            .title
            .as_deref(),
        Some("Menu, redrawn")
    );
    assert!(
        slow_waiting(&runtime),
        "the replacement shows the choice still running"
    );
    assert_eq!(
        tab_content(&runtime, "menu", "menu/choice:menu:slow"),
        vec!["started".to_string()],
        "the choice's tab is carried into the replacement"
    );

    pump_until(
        &mut runtime,
        "the choice to finish into the replacement",
        |r| !slow_waiting(r),
    );
    assert_eq!(
        tab_content(&runtime, "menu", "menu/choice:menu:slow"),
        vec!["started".to_string(), "done after the replace".to_string()]
    );
    let stream = runtime
        .ctx
        .app
        .get_muxbox_by_id("menu")
        .unwrap()
        .streams
        .get("menu/choice:menu:slow")
        .unwrap();
    assert_eq!(stream.status, crate::model::stream::StreamStatus::Exited(0));
}

/// A focused menu of eight rows whose entries are `item <n>`, id `c<n>`, for each n of `entries`, as a program
/// sends it with `replace_box`.
fn long_menu(entries: impl IntoIterator<Item = usize>) -> String {
    let choices: Vec<String> = entries
        .into_iter()
        .map(|n| format!(r#"{{"id": "c{n}", "content": "item {n}", "script": ["echo {n}"]}}"#))
        .collect();
    format!(
        r#"{{"id": "menu", "title": "Menu", "position": {{"x1": "0", "y1": "0", "x2": "39", "y2": "9"}},
            "tab_order": 1, "selected": true, "content_align": "top_left", "padding": {{"top": 0}},
            "choices": [{}]}}"#,
        choices.join(", ")
    )
}

fn long_menu_runtime(entries: impl IntoIterator<Item = usize>) -> Runtime<MemoryDisplay> {
    let yaml = format!(
        "app:\n  layouts:\n    - id: main\n      root: true\n      children:\n        - {}\n",
        long_menu(entries)
    );
    runtime(&yaml, 40, 10)
}

/// The id of the menu's selected entry, and the first row of the menu the box shows.
fn menu_reading(runtime: &mut Runtime<MemoryDisplay>) -> (Option<String>, usize) {
    let selected = runtime
        .ctx
        .app
        .get_muxbox_by_id("menu")
        .and_then(|b| b.choices_stream())
        .and_then(|s| s.choices.as_ref())
        .and_then(|choices| choices.iter().find(|c| c.selected))
        .map(|c| c.id.clone());
    let offset = runtime
        .views()
        .into_iter()
        .find(|view| view.id == "menu")
        .and_then(|view| view.body)
        .expect("the menu is shown")
        .offset_y;
    (selected, offset)
}

fn replace_menu(runtime: &mut Runtime<MemoryDisplay>, entries: impl IntoIterator<Item = usize>) {
    let reply = runtime.handle_socket(SocketFunction::ReplaceBox {
        box_id: "menu".into(),
        new_box: long_menu(entries).parse().unwrap(),
    });
    assert!(reply.ok, "{:?}", reply.error);
    runtime.render();
}

#[test]
fn replacing_a_menu_keeps_the_selected_entry_and_the_scroll_while_the_entry_remains() {
    // Twenty entries in eight rows. Down twelve times selects item 13 and scrolls it to the last row (rows 5 to
    // 12 are shown); Up three times selects item 10 without scrolling.
    let mut runtime = long_menu_runtime(1..=20);
    for _ in 0..12 {
        press(&mut runtime, KeyCode::Down);
    }
    for _ in 0..3 {
        press(&mut runtime, KeyCode::Up);
    }
    assert_eq!(menu_reading(&mut runtime), (Some("c10".to_string()), 5));
    assert!(screen_contains(&runtime, "► item 10"));

    // The program adds an entry above and two below: item 10 is still there, one row lower. The menu keeps its
    // rows, not its scroll in percent, which in the longer menu would be row 6.
    replace_menu(&mut runtime, (0..=22).collect::<Vec<_>>());
    assert_eq!(
        menu_reading(&mut runtime),
        (Some("c10".to_string()), 5),
        "the selection follows its id and the menu stays on the rows it showed"
    );
    assert!(screen_contains(&runtime, "► item 10"));
    assert!(
        screen_contains(&runtime, "item 5 ") && !screen_contains(&runtime, "item 4 "),
        "the rows from row 5 are shown, now items 5 to 12"
    );

    // Down moves on from the kept selection.
    press(&mut runtime, KeyCode::Down);
    assert_eq!(menu_reading(&mut runtime).0, Some("c11".to_string()));
}

#[test]
fn replacing_a_menu_brings_the_kept_selection_into_view_when_the_old_scroll_no_longer_shows_it() {
    let mut runtime = long_menu_runtime(1..=20);
    for _ in 0..12 {
        press(&mut runtime, KeyCode::Down);
    }
    assert_eq!(menu_reading(&mut runtime), (Some("c13".to_string()), 5));
    // Three entries come in above: item 13 moves to row 15, below the eight rows from row 5.
    let mut entries: Vec<usize> = vec![100, 101, 102];
    entries.extend(1..=20);
    replace_menu(&mut runtime, entries);
    assert_eq!(
        menu_reading(&mut runtime),
        (Some("c13".to_string()), 8),
        "the menu scrolls only as far as the arrow keys would, to show item 13 on its last row"
    );
    assert!(screen_contains(&runtime, "► item 13"));
}

#[test]
fn a_menu_replaced_while_its_layout_is_hidden_keeps_its_selection_and_scroll_for_when_it_is_shown()
{
    let yaml = format!(
        "app:\n  layouts:\n    - id: main\n      root: true\n      children:\n        - {}\n    - id: other\n      children:\n        - {{id: note, position: {{x1: \"0\", y1: \"0\", x2: \"39\", y2: \"9\"}}, content: elsewhere}}\n",
        long_menu(1..=20)
    );
    let mut runtime = runtime(&yaml, 40, 10);
    for _ in 0..12 {
        press(&mut runtime, KeyCode::Down);
    }
    assert_eq!(menu_reading(&mut runtime), (Some("c13".to_string()), 5));
    let switch = |runtime: &mut Runtime<MemoryDisplay>, layout: &str| {
        let reply = runtime.handle_socket(SocketFunction::SwitchActiveLayout {
            layout_id: layout.into(),
        });
        assert!(reply.ok, "{:?}", reply.error);
        runtime.render();
    };
    switch(&mut runtime, "other");
    replace_menu(&mut runtime, 1..=20);
    switch(&mut runtime, "main");
    assert_eq!(menu_reading(&mut runtime), (Some("c13".to_string()), 5));
    assert!(screen_contains(&runtime, "► item 13"));
}

#[test]
fn replacing_a_menu_without_the_selected_entry_selects_the_first_and_shows_the_top() {
    let mut runtime = long_menu_runtime(1..=20);
    for _ in 0..12 {
        press(&mut runtime, KeyCode::Down);
    }
    assert_eq!(menu_reading(&mut runtime), (Some("c13".to_string()), 5));
    replace_menu(
        &mut runtime,
        (1..=20).filter(|n| *n != 13).collect::<Vec<_>>(),
    );
    assert_eq!(menu_reading(&mut runtime), (Some("c1".to_string()), 0));
    assert!(screen_contains(&runtime, "► item 1 "));
}

#[test]
fn replacing_a_box_stops_its_own_script_the_terminal_shown_in_it_and_what_runs_in_a_child_it_drops()
{
    // What the box's definition runs — its own script, and a terminal shown in it — ends with the definition; and a
    // child the replacement no longer has is gone, with everything running for it.
    let yaml = r#"
app:
  layouts:
    - id: main
      root: true
      children:
        - id: sleeper
          position: {x1: "0", y1: "0", x2: "39", y2: "4"}
          execution_mode: Thread
          script: LONG_RUNNING
        - id: term
          position: {x1: "0", y1: "5", x2: "39", y2: "9"}
          content: idle
        - id: outer
          position: {x1: "40", y1: "0", x2: "79", y2: "9"}
          children:
            - id: inner
              position: {x1: "0", y1: "0", x2: "100%", y2: "100%"}
              execution_mode: Thread
              script: LONG_RUNNING
"#
    .replace("LONG_RUNNING", LONG_RUNNING);
    let mut runtime = runtime(&yaml, 80, 10);
    pump_until(&mut runtime, "both scripts to start", |r| {
        tab_content(r, "sleeper", "sleeper/script") == vec!["started".to_string()]
            && tab_content(r, "inner", "inner/script") == vec!["started".to_string()]
    });
    let reply = runtime.handle_socket(SocketFunction::SpawnPtyProcess {
        box_id: "term".into(),
        script: vec![LONG_TERMINAL.into()],
        redirect_output: None,
    });
    assert!(reply.ok, "{:?}", reply.error);
    let pids: Vec<u32> = runtime.executor.runs().map(|(_, run)| run.pid()).collect();
    assert_eq!(pids.len(), 3, "the two boxes' scripts and the terminal run");

    for (id, rest) in [
        (
            "sleeper",
            r#""position": {"x1": "0", "y1": "0", "x2": "39", "y2": "4"}, "content": "replaced""#,
        ),
        (
            "term",
            r#""position": {"x1": "0", "y1": "5", "x2": "39", "y2": "9"}, "content": "replaced""#,
        ),
        (
            "outer",
            r#""position": {"x1": "40", "y1": "0", "x2": "79", "y2": "9"}, "content": "no child now""#,
        ),
    ] {
        let reply = runtime.handle_socket(SocketFunction::ReplaceBox {
            box_id: id.into(),
            new_box: format!(r#"{{"id": "{}", {}}}"#, id, rest).parse().unwrap(),
        });
        assert!(reply.ok, "{:?}", reply.error);
    }
    let not_stopped: Vec<_> = runtime
        .executor
        .runs()
        .filter(|(_, run)| !run.stop_requested)
        .map(|(_, run)| run.origin.clone())
        .collect();
    assert!(
        not_stopped.is_empty(),
        "runs not stopped by replacing their boxes: {:?}",
        not_stopped
    );
    // Stopped, they end well within their sleep.
    let deadline = Instant::now() + HANG_BOUND;
    while runtime.executor.runs().count() > 0 {
        assert!(
            Instant::now() < deadline,
            "runs still under way {:?} after their boxes were replaced",
            HANG_BOUND
        );
        while let Ok(event) = runtime.events.recv_timeout(Duration::from_millis(5)) {
            runtime.handle(event);
        }
    }
    #[cfg(unix)]
    for pid in pids {
        // Nothing is left in either run's process group.
        let deadline = Instant::now() + HANG_BOUND;
        while unsafe { libc::kill(-(pid as i32), 0) } == 0 {
            assert!(
                Instant::now() < deadline,
                "process group {} survived its box's replacement",
                pid
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

/// A terminal program that runs until it is stopped.
#[cfg(unix)]
const LONG_TERMINAL: &str = "sleep 600";
#[cfg(windows)]
const LONG_TERMINAL: &str = "Start-Sleep 600";

#[test]
fn a_terminal_for_a_box_in_no_layout_is_refused_naming_the_box() {
    let yaml = r#"
app:
  layouts:
    - id: main
      root: true
      children:
        - id: shown
          position: {x1: "0", y1: "0", x2: "39", y2: "9"}
          content: here
    - id: other
      children:
        - id: hidden
          position: {x1: "0", y1: "0", x2: "39", y2: "9"}
          content: there
"#;
    let mut runtime = runtime(yaml, 40, 10);
    for (box_id, redirect_output) in [("nowhere", None), ("hidden", Some("nowhere".to_string()))] {
        let reply = runtime.handle_socket(SocketFunction::SpawnPtyProcess {
            box_id: box_id.into(),
            script: vec![LONG_TERMINAL.into()],
            redirect_output,
        });
        assert!(!reply.ok, "a terminal for box 'nowhere' was started");
        assert_eq!(reply.error.as_deref(), Some("there is no box 'nowhere'"));
    }
    assert_eq!(runtime.executor.runs().count(), 0);
}

#[test]
fn a_restarted_terminal_takes_its_box_s_size_as_it_is_then() {
    let yaml = r#"
app:
  layouts:
    - id: main
      root: true
      children:
        - id: term
          position: {x1: "0%", y1: "0%", x2: "50%", y2: "100%"}
          content: idle
"#;
    let mut runtime = runtime(yaml, 40, 10);
    let origin = crate::model::stream::RunOrigin::SocketSpawn {
        box_id: "term".into(),
    };
    let size_of = |runtime: &Runtime<MemoryDisplay>, run| {
        runtime.executor.get(run).unwrap().pty().unwrap().size()
    };
    let reply = runtime.handle_socket(SocketFunction::SpawnPtyProcess {
        box_id: "term".into(),
        script: vec![LONG_TERMINAL.into()],
        redirect_output: None,
    });
    assert!(reply.ok, "{:?}", reply.error);
    let first = runtime.executor.run_for_origin(&origin).unwrap();
    let started = size_of(&runtime, first);

    runtime.display.set_size(100, 30);
    runtime.handle(Event::Input(TermEvent::Resize(100, 30)));
    runtime.render();
    let resized = size_of(&runtime, first);
    assert_ne!(resized, started, "the terminal follows its box");

    let reply = runtime.handle_socket(SocketFunction::RestartPtyProcess {
        box_id: "term".into(),
    });
    assert!(reply.ok, "{:?}", reply.error);
    pump_until(&mut runtime, "the terminal to start again", |r| {
        r.executor
            .run_for_origin(&origin)
            .is_some_and(|run| run != first)
    });
    let second = runtime.executor.run_for_origin(&origin).unwrap();
    assert_eq!(size_of(&runtime, second), resized);
}

/// Prints the answer the choice's confirmation was given.
#[cfg(unix)]
const PRINT_OPTION: &str = r#"['echo "picked $BOXMUX_OPTION"']"#;
#[cfg(windows)]
const PRINT_OPTION: &str = r#"['echo "picked $env:BOXMUX_OPTION"']"#;

/// A menu whose choices ask before they run: `restart` with the default answers, `deploy` with
/// its own, of which `abort` cancels.
fn confirm_menu() -> String {
    r#"
app:
  layouts:
    - id: main
      root: true
      children:
        - id: menu
          title: Menu
          position: {x1: "0", y1: "0", x2: "39", y2: "5"}
          tab_order: 1
          choices:
            - id: restart
              content: Restart the service
              script: PRINT_OPTION
              confirm:
                text: Restart the service now? Everyone using it is disconnected.
            - id: deploy
              content: Deploy
              script: PRINT_OPTION
              confirm:
                text: Deploy where?
                options:
                  - {id: staging, content: Staging}
                  - {id: prod, content: Production}
                  - {id: abort, content: Not now}
                cancel: abort
    - id: other
      children:
        - id: elsewhere
          position: {x1: "0", y1: "0", x2: "79", y2: "19"}
          content: Another layout
"#
    .replace("PRINT_OPTION", PRINT_OPTION)
}

/// The output of the choice `choice_id` of the menu, once its run printed.
fn picked(runtime: &mut Runtime<MemoryDisplay>, choice_id: &str) -> Vec<String> {
    let stream = format!("menu/choice:menu:{choice_id}");
    pump_until(runtime, "the choice's output", |r| {
        !tab_content(r, "menu", &stream).is_empty() && r.executor.runs().next().is_none()
    });
    tab_content(runtime, "menu", &stream)
}

/// Nothing ran, nothing is running and no tab opened: the menu has only its choices.
fn assert_nothing_ran(runtime: &Runtime<MemoryDisplay>, what: &str) {
    assert!(
        runtime.executor.runs().next().is_none(),
        "{what}: a run was started"
    );
    assert_eq!(
        runtime
            .ctx
            .app
            .get_muxbox_by_id("menu")
            .unwrap()
            .get_tab_stream_ids(),
        vec!["menu/choices".to_string()],
        "{what}: a tab opened"
    );
}

fn press(runtime: &mut Runtime<MemoryDisplay>, code: KeyCode) {
    runtime.handle(key(code, KeyModifiers::NONE));
    runtime.render();
}

#[test]
fn a_choice_with_a_confirmation_asks_first_and_runs_on_yes_with_the_answer_s_id() {
    let mut runtime = runtime(&confirm_menu(), 80, 20);
    // Enter activates the first choice, which is selected.
    press(&mut runtime, KeyCode::Enter);
    assert!(
        screen_contains(&runtime, "Restart the service now? Everyone using it is"),
        "the window shows the question"
    );
    assert!(
        screen_contains(&runtime, " Yes    Cancel "),
        "and the default answers"
    );
    assert_nothing_ran(&runtime, "asked");
    // Yes is marked; Enter presses it.
    press(&mut runtime, KeyCode::Enter);
    assert!(
        !screen_contains(&runtime, " Yes    Cancel "),
        "the window closed"
    );
    assert_eq!(
        picked(&mut runtime, "restart"),
        vec!["picked yes".to_string()]
    );
}

#[test]
fn clicking_one_of_a_choice_s_own_answers_runs_it_with_that_answer_s_id() {
    let mut runtime = runtime(&confirm_menu(), 80, 20);
    let at = find(&runtime, "Deploy");
    click(&mut runtime, at);
    assert!(screen_contains(&runtime, "Deploy where?"));
    let at = find(&runtime, "Production");
    click(&mut runtime, at);
    assert_eq!(
        picked(&mut runtime, "deploy"),
        vec!["picked prod".to_string()]
    );
}

#[test]
fn the_arrow_keys_move_between_the_answers_and_enter_presses_the_one_marked() {
    let mut runtime = runtime(&confirm_menu(), 80, 20);
    let at = find(&runtime, "Deploy");
    click(&mut runtime, at);
    // Staging is marked: Right, Right reach Not now, and Left goes back to Production.
    press(&mut runtime, KeyCode::Right);
    press(&mut runtime, KeyCode::Right);
    press(&mut runtime, KeyCode::Left);
    press(&mut runtime, KeyCode::Enter);
    assert_eq!(
        picked(&mut runtime, "deploy"),
        vec!["picked prod".to_string()]
    );
}

/// Something done to a running runtime.
type Act = dyn Fn(&mut Runtime<MemoryDisplay>);

#[test]
fn the_answer_that_cancels_escape_and_a_click_outside_close_the_window_and_run_nothing() {
    let cancel_with = |cancel: &Act| {
        let mut runtime = runtime(&confirm_menu(), 80, 20);
        let at = find(&runtime, "Deploy");
        click(&mut runtime, at);
        assert!(screen_contains(&runtime, "Deploy where?"));
        cancel(&mut runtime);
        runtime
    };
    let cases: [(&str, &Act); 4] = [
        ("the cancel answer", &|r| {
            let at = find(r, "Not now");
            click(r, at);
        }),
        ("Escape", &|r| press(r, KeyCode::Esc)),
        ("a click outside", &|r| click(r, (1, 18))),
        ("the cancel answer by keyboard", &|r| {
            press(r, KeyCode::Left);
            press(r, KeyCode::Enter);
        }),
    ];
    for (what, cancel) in cases {
        let mut runtime = cancel_with(cancel);
        assert!(
            !screen_contains(&runtime, "Deploy where?"),
            "{what}: the window closed"
        );
        assert_nothing_ran(&runtime, what);
        // Nothing starts later either.
        let start = Instant::now();
        pump_until(&mut runtime, "a moment", |_| {
            start.elapsed() > Duration::from_millis(300)
        });
        assert_nothing_ran(&runtime, what);
    }

    // The default Cancel cancels too.
    let mut runtime = runtime(&confirm_menu(), 80, 20);
    press(&mut runtime, KeyCode::Enter);
    let at = find(&runtime, "Cancel");
    click(&mut runtime, at);
    assert!(!screen_contains(&runtime, " Yes    Cancel "));
    assert_nothing_ran(&runtime, "Cancel");
}

#[test]
fn an_open_confirmation_takes_every_key_and_click() {
    let mut runtime = runtime(&confirm_menu(), 80, 20);
    let at = find(&runtime, "Deploy");
    click(&mut runtime, at);
    // q would quit, Tab would move the focus, and a click on the menu would run a choice.
    press(&mut runtime, KeyCode::Char('q'));
    assert!(!runtime.quit, "q went to the layout");
    let restart = find(&runtime, "Restart the service");
    click(&mut runtime, (restart.0, restart.1));
    // The click was outside the window, so it cancelled, and started nothing.
    assert!(!screen_contains(&runtime, "Deploy where?"));
    assert_nothing_ran(&runtime, "a click on the menu under the window");
}

#[test]
fn a_confirmation_whose_choice_leaves_the_shown_layout_closes_and_says_so() {
    let mut runtime = runtime(&confirm_menu(), 80, 20);
    press(&mut runtime, KeyCode::Enter);
    assert!(screen_contains(&runtime, " Yes    Cancel "));
    let (reply, answer) = crossbeam_channel::unbounded();
    runtime.handle(Event::Socket {
        function: SocketFunction::SwitchActiveLayout {
            layout_id: "other".into(),
        },
        reply,
    });
    assert!(answer.recv().unwrap().ok);
    runtime.render();
    assert!(
        !screen_contains(&runtime, " Yes    Cancel "),
        "the window closed"
    );
    let notice = runtime
        .notice
        .as_ref()
        .map(|n| n.text.clone())
        .unwrap_or_default();
    assert!(
        notice.contains("confirmation of choice 'restart' closed"),
        "{notice}"
    );
    // Enter in the other layout presses nothing.
    press(&mut runtime, KeyCode::Enter);
    assert!(runtime.executor.runs().next().is_none());
}

fn tab_labels(runtime: &Runtime<MemoryDisplay>, box_id: &str) -> Vec<String> {
    runtime
        .ctx
        .app
        .get_muxbox_by_id(box_id)
        .unwrap()
        .get_tab_labels()
}

#[test]
fn replace_box_content_targeting_content_replaces_the_box_s_own_tab() {
    let yaml = r#"
app:
  layouts:
    - id: main
      root: true
      children:
        - id: status
          title: Status
          position: {x1: "0", y1: "0", x2: "39", y2: "9"}
          content: starting
        - id: both
          position: {x1: "40", y1: "0", x2: "79", y2: "9"}
          content: static
          script: ["echo scripted"]
        - id: bare
          title: Bare
          position: {x1: "0", y1: "10", x2: "39", y2: "19"}
"#;
    let mut runtime = runtime(yaml, 80, 20);
    let replace = |box_id: &str, content: &str, success: bool| SocketFunction::ReplaceBoxContent {
        box_id: box_id.into(),
        content: content.into(),
        success,
        target: ContentTarget::Content,
    };

    let reply = runtime.handle_socket(replace("status", "deployed", true));
    assert!(reply.ok, "{:?}", reply.error);
    runtime.render();
    assert!(screen_contains(&runtime, "deployed"));
    assert!(!screen_contains(&runtime, "starting"));
    assert_eq!(
        tab_labels(&runtime, "status"),
        vec!["Status"],
        "still one tab"
    );
    let status = runtime.ctx.app.get_muxbox_by_id("status").unwrap();
    assert_eq!(status.content.as_deref(), Some("deployed"));
    assert!(!status.in_error_state());

    // A failure shows the box's own content in its error colors.
    let reply = runtime.handle_socket(replace("status", "deploy failed", false));
    assert!(reply.ok, "{:?}", reply.error);
    assert_eq!(tab_labels(&runtime, "status"), vec!["Status"]);
    assert!(runtime
        .ctx
        .app
        .get_muxbox_by_id("status")
        .unwrap()
        .in_error_state());

    // The content tab of a box with a script is replaced and shown; no tab is added.
    pump_until(&mut runtime, "the script's output", |r| {
        r.ctx.app.get_muxbox_by_id("both").unwrap().streams["both/script"].content
            == vec!["scripted"]
    });
    runtime
        .ctx
        .app
        .get_muxbox_by_id_mut("both")
        .unwrap()
        .switch_to_stream("both/script");
    let reply = runtime.handle_socket(replace("both", "new static", true));
    assert!(reply.ok, "{:?}", reply.error);
    runtime.render();
    assert_eq!(tab_labels(&runtime, "both"), vec!["Content", "Output"]);
    assert!(screen_contains(&runtime, "new static"));

    // A box with no content tab gets one, first, and it is the box's only tab.
    let reply = runtime.handle_socket(replace("bare", "now with text", true));
    assert!(reply.ok, "{:?}", reply.error);
    runtime.render();
    assert_eq!(tab_labels(&runtime, "bare"), vec!["Bare"]);
    assert!(screen_contains(&runtime, "now with text"));

    // The socket target is still a tab of its own.
    let reply = runtime.handle_socket(SocketFunction::ReplaceBoxContent {
        box_id: "status".into(),
        content: "pushed".into(),
        success: true,
        target: ContentTarget::Socket,
    });
    assert!(reply.ok, "{:?}", reply.error);
    assert_eq!(tab_labels(&runtime, "status"), vec!["Status", "Socket"]);
}

/// A temporary folder for one file box test, with the configuration of a box `log` showing
/// `file` (relative to the configuration file) with `extra` fields, in a 60x12 screen.
fn file_box_runtime(dir: &std::path::Path, file: &str, extra: &str) -> Runtime<MemoryDisplay> {
    let yaml = format!(
        r#"
app:
  layouts:
    - id: main
      root: true
      children:
        - id: log
          title: Log
          position: {{x1: "0", y1: "0", x2: "59", y2: "11"}}
          file: {file}
{extra}
"#,
        file = serde_json::to_string(file).unwrap(),
        extra = extra
    );
    let config = dir.join("app.yaml");
    std::fs::write(&config, &yaml).unwrap();
    let app = load_app_from_str(&yaml, config.to_str().unwrap()).expect("the configuration loads");
    let mut ctx = AppContext::new(app, Config::new(1, false, false).unwrap());
    ctx.yaml_file_path = Some(config);
    let (sender, events) = crossbeam_channel::unbounded();
    let mut runtime = Runtime::new(ctx, MemoryDisplay::new(60, 12), sender, events, None);
    runtime.activate_layout_runs();
    runtime.render();
    runtime
}

/// Waits for the next events, handles them and draws the frame they make, until `done` holds.
/// Only events wake it, never a timer, so what it waits for must come from the platform's file
/// watching; it fails when the hang bound passes first.
fn pump_events_until(
    runtime: &mut Runtime<MemoryDisplay>,
    what: &str,
    done: impl Fn(&Runtime<MemoryDisplay>) -> bool,
) {
    let deadline = Instant::now() + HANG_BOUND;
    while !done(runtime) {
        let event = runtime.events.recv_deadline(deadline).unwrap_or_else(|_| {
            panic!(
                "nothing was reported for {:?} while waiting for {}; screen:\n{}",
                HANG_BOUND,
                what,
                runtime.display.rows().join("\n")
            )
        });
        runtime.handle(event);
        while let Ok(event) = runtime.events.try_recv() {
            runtime.handle(event);
        }
        // What they changed is drawn in the next frame, as the event loop draws it: at the
        // first moment it wakes for, which is no later than the frame delay after the last.
        runtime.tick(Instant::now());
        let frame_by = Instant::now() + Duration::from_millis(runtime.ctx.config.frame_delay);
        while runtime.dirty {
            let wake = runtime.next_wakeup();
            assert!(wake <= frame_by, "the change waits for more than one frame");
            std::thread::sleep(wake.saturating_duration_since(Instant::now()));
            runtime.tick(Instant::now());
        }
        assert!(
            Instant::now() < deadline,
            "timed out waiting for {}; screen:\n{}",
            what,
            runtime.display.rows().join("\n")
        );
    }
}

#[test]
fn a_file_box_redraws_in_the_frame_after_its_file_changes_with_no_refresh() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("status.txt"), "first version\n").unwrap();
    let mut runtime = file_box_runtime(dir.path(), "status.txt", "");
    assert!(screen_contains(&runtime, "first version"));
    assert_eq!(tab_labels(&runtime, "log"), vec!["Log"]);
    assert!(runtime.refresh.is_empty(), "nothing is scheduled to poll");

    std::fs::write(dir.path().join("status.txt"), "second version\n").unwrap();
    pump_events_until(&mut runtime, "the second version", |r| {
        screen_contains(r, "second version")
    });
    assert!(!screen_contains(&runtime, "first version"));

    // Written to a new file and renamed over the old one, as editors save.
    std::fs::write(dir.path().join("status.txt.new"), "third version\n").unwrap();
    std::fs::rename(
        dir.path().join("status.txt.new"),
        dir.path().join("status.txt"),
    )
    .unwrap();
    pump_events_until(&mut runtime, "the replacing file", |r| {
        screen_contains(r, "third version")
    });
    // The new file is watched, not the one it replaced.
    std::fs::write(dir.path().join("status.txt"), "fourth version\n").unwrap();
    pump_events_until(&mut runtime, "a write to the replacing file", |r| {
        screen_contains(r, "fourth version")
    });
}

#[test]
fn a_missing_file_shows_a_placeholder_until_it_appears_in_folders_made_later() {
    let dir = tempfile::tempdir().unwrap();
    let mut runtime = file_box_runtime(dir.path(), "out/deploy/status.txt", "");
    assert!(
        screen_contains(&runtime, "Waiting for this file to appear:"),
        "{}",
        runtime.display.rows().join("\n")
    );
    assert!(screen_contains(&runtime, "out/deploy/status.txt"));
    assert!(!runtime
        .ctx
        .app
        .get_muxbox_by_id("log")
        .unwrap()
        .in_error_state());

    std::fs::create_dir(dir.path().join("out")).unwrap();
    std::fs::create_dir(dir.path().join("out/deploy")).unwrap();
    std::fs::write(dir.path().join("out/deploy/status.txt"), "deployed\n").unwrap();
    pump_events_until(&mut runtime, "the file made in new folders", |r| {
        screen_contains(r, "deployed")
    });

    std::fs::remove_dir_all(dir.path().join("out")).unwrap();
    pump_events_until(&mut runtime, "the placeholder again", |r| {
        screen_contains(r, "Waiting for this file to appear:")
    });
    std::fs::create_dir_all(dir.path().join("out/deploy")).unwrap();
    std::fs::write(dir.path().join("out/deploy/status.txt"), "redeployed\n").unwrap();
    pump_events_until(&mut runtime, "the file made again", |r| {
        screen_contains(r, "redeployed")
    });
}

#[test]
fn a_file_box_whose_path_is_a_folder_says_so_in_its_error_colors() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("logs")).unwrap();
    let runtime = file_box_runtime(dir.path(), "logs", "");
    assert!(screen_contains(&runtime, "This is a folder, not a file"));
    assert!(runtime
        .ctx
        .app
        .get_muxbox_by_id("log")
        .unwrap()
        .in_error_state());
}

fn numbered(from: usize, to: usize) -> String {
    (from..=to).map(|n| format!("line {}\n", n)).collect()
}

fn append(path: &std::path::Path, text: &str) {
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new().append(true).open(path).unwrap();
    file.write_all(text.as_bytes()).unwrap();
}

#[test]
fn following_a_growing_log_keeps_to_its_bottom_until_the_reader_scrolls_up() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("build.log");
    std::fs::write(&log, numbered(1, 30)).unwrap();
    let mut runtime = file_box_runtime(dir.path(), "build.log", "          follow: true");
    assert!(screen_contains(&runtime, "line 30"), "it opens at the end");
    assert!(!screen_contains(&runtime, "line 1 "));

    append(&log, &numbered(31, 40));
    pump_events_until(&mut runtime, "the appended lines", |r| {
        screen_contains(r, "line 40")
    });
    assert!(!screen_contains(&runtime, "line 25"), "kept to the bottom");

    // A line written in two parts shows as one line, once.
    append(&log, "half of line");
    pump_events_until(&mut runtime, "the line's first half", |r| {
        screen_contains(r, "half of line")
    });
    append(&log, " 41\n");
    pump_events_until(&mut runtime, "the whole line", |r| {
        screen_contains(r, "half of line 41")
    });
    let lines = &runtime.ctx.app.get_muxbox_by_id("log").unwrap().streams["log/file"].content;
    assert_eq!(lines.len(), 41, "{:?}", lines);
    assert_eq!(lines[40], "half of line 41");

    // Scrolled up to read, the reader stays where they are.
    runtime
        .ctx
        .app
        .get_muxbox_by_id_mut("log")
        .unwrap()
        .vertical_scroll = Some(0.0);
    append(&log, &numbered(42, 42));
    pump_events_until(&mut runtime, "line 42 read", |r| {
        r.ctx.app.get_muxbox_by_id("log").unwrap().streams["log/file"]
            .content
            .len()
            == 42
    });
    assert!(screen_contains(&runtime, "line 1 "));
    assert!(!screen_contains(&runtime, "line 42"));

    // Back at the bottom, it follows again.
    runtime
        .ctx
        .app
        .get_muxbox_by_id_mut("log")
        .unwrap()
        .vertical_scroll = Some(100.0);
    append(&log, &numbered(43, 43));
    pump_events_until(&mut runtime, "line 43", |r| screen_contains(r, "line 43"));

    // A truncated log starts again from its beginning.
    std::fs::write(&log, "rotated\n").unwrap();
    pump_events_until(&mut runtime, "the truncated log", |r| {
        r.ctx.app.get_muxbox_by_id("log").unwrap().streams["log/file"].content == vec!["rotated"]
    });
}

#[test]
fn file_boxes_added_replaced_and_removed_through_the_socket_watch_their_files() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("a.txt"), "file a\n").unwrap();
    std::fs::write(dir.path().join("b.txt"), "file b\n").unwrap();
    let mut runtime = file_box_runtime(dir.path(), "a.txt", "");
    let file_box = |id: &str, file: &std::path::Path, y: u16| {
        serde_json::json!({
            "id": id,
            "position": {"x1": "0", "y1": y.to_string(), "x2": "59", "y2": (y + 4).to_string()},
            "file": file.to_str().unwrap(),
        })
        .try_into()
        .unwrap()
    };

    let reply = runtime.handle_socket(SocketFunction::ReplaceBox {
        box_id: "log".into(),
        new_box: file_box("log", &dir.path().join("b.txt"), 0),
    });
    assert!(reply.ok, "{:?}", reply.error);
    runtime.render();
    assert!(screen_contains(&runtime, "file b"));
    std::fs::write(dir.path().join("a.txt"), "a changed\n").unwrap();
    std::fs::write(dir.path().join("b.txt"), "b changed\n").unwrap();
    pump_events_until(&mut runtime, "the replacement's file", |r| {
        screen_contains(r, "b changed")
    });

    let reply = runtime.handle_socket(SocketFunction::AddBox {
        layout_id: "main".into(),
        parent_id: None,
        muxbox: file_box("added", &dir.path().join("a.txt"), 6),
    });
    assert!(reply.ok, "{:?}", reply.error);
    runtime.render();
    assert!(screen_contains(&runtime, "a changed"));

    let reply = runtime.handle_socket(SocketFunction::RemoveBox {
        box_id: "added".into(),
    });
    assert!(reply.ok, "{:?}", reply.error);
    let reply = runtime.handle_socket(SocketFunction::RemoveBox {
        box_id: "log".into(),
    });
    assert!(reply.ok, "{:?}", reply.error);
    assert!(
        runtime.files.is_idle(),
        "the removed boxes' watches are ended"
    );
}

use crate::model::appearance::ColorName;
use crate::render::screen::Color;
use crate::render::theme::palette;

/// A queue of items whose choices carry colors of their own, by priority, and one that does not.
const COLORED_MENU: &str = r#"
app:
  layouts:
    - id: main
      root: true
      children:
        - id: queue
          title: Queue
          position: {x1: "0", y1: "0", x2: "39", y2: "9"}
          tab_order: 1
          choices:
            - id: urgent
              content: Urgent item
              fg_color: bright_red
              bg_color: black
              selected_fg_color: black
              selected_bg_color: bright_red
            - id: review
              content: Review item
              fg_color: yellow
              bg_color: blue
              selected_fg_color: blue
              selected_bg_color: yellow
            - id: plain
              content: Plain item
"#;

/// The text and background colors of the cells of `text` on screen and of the two cells of the
/// entry's marker before it, which every cell of them must share.
fn colors_of(runtime: &Runtime<MemoryDisplay>, text: &str) -> (Color, Color) {
    let (x, y) = find(runtime, text);
    let frame = runtime.display.frame.as_ref().expect("a frame was drawn");
    let start = x as usize - 2;
    let cells: Vec<(Color, Color)> = (start..x as usize + text.chars().count())
        .map(|column| {
            let cell = frame
                .get(column, y as usize)
                .expect("the cell is on screen");
            (cell.style.fg, cell.style.bg)
        })
        .collect();
    assert!(
        cells.iter().all(|colors| *colors == cells[0]),
        "every cell of '{}' and its marker has the same colors: {:?}",
        text,
        cells
    );
    cells[0]
}

fn named(fg: ColorName, bg: ColorName) -> (Color, Color) {
    (fg.color(), bg.color())
}

#[test]
fn each_choice_is_drawn_in_its_own_colors_selected_and_not() {
    let mut runtime = runtime(COLORED_MENU, 40, 10);
    let theme = palette();
    let selected = (theme.menu_selected.fg, theme.menu_selected.bg);
    let plain = (theme.fg, theme.bg);

    assert_eq!(
        colors_of(&runtime, "Urgent item"),
        named(ColorName::Black, ColorName::BrightRed),
        "the selected entry in its selected colors"
    );
    assert_eq!(
        colors_of(&runtime, "Review item"),
        named(ColorName::Yellow, ColorName::Blue)
    );
    assert_eq!(
        colors_of(&runtime, "Plain item"),
        plain,
        "an entry without colors of its own in the box's"
    );

    runtime.handle(key(KeyCode::Down, KeyModifiers::NONE));
    runtime.render();
    assert_eq!(
        colors_of(&runtime, "Urgent item"),
        named(ColorName::BrightRed, ColorName::Black)
    );
    assert_eq!(
        colors_of(&runtime, "Review item"),
        named(ColorName::Blue, ColorName::Yellow)
    );

    runtime.handle(key(KeyCode::Down, KeyModifiers::NONE));
    runtime.render();
    assert_eq!(
        colors_of(&runtime, "Review item"),
        named(ColorName::Yellow, ColorName::Blue)
    );
    assert_eq!(
        colors_of(&runtime, "Plain item"),
        selected,
        "the selected entry without colors of its own in the box's selected colors"
    );

    // The entry under the pointer shows the box's hover colors, as every entry does.
    let at = find(&runtime, "Urgent item");
    runtime.handle(mouse(MouseEventKind::Moved, at.0, at.1));
    runtime.render();
    assert_eq!(
        colors_of(&runtime, "Urgent item"),
        (theme.menu_hovered.fg, theme.menu_hovered.bg)
    );
}

#[test]
fn a_choice_without_its_selected_colors_is_drawn_selected_in_the_box_selected_colors() {
    // A choice's selected colors stand for the selection mark, as the box's do: its plain colors
    // never mark it selected.
    let yaml = COLORED_MENU
        .replace("              selected_fg_color: black\n", "")
        .replace("              selected_bg_color: bright_red\n", "");
    let runtime = runtime(&yaml, 40, 10);
    let theme = palette();
    assert_eq!(
        colors_of(&runtime, "Urgent item"),
        (theme.menu_selected.fg, theme.menu_selected.bg)
    );
}

#[test]
fn the_colors_of_a_choice_change_on_a_running_layout_through_the_socket() {
    let mut runtime = runtime(COLORED_MENU, 40, 10);
    // A request as a client writes it on the socket, read as the server reads it.
    let request = serde_json::json!({
        "command": "replace_box",
        "box_id": "queue",
        "new_box": {
            "id": "queue",
            "title": "Queue",
            "position": {"x1": "0", "y1": "0", "x2": "39", "y2": "9"},
            "tab_order": 1,
            "choices": [
                {"id": "urgent", "content": "Urgent item",
                 "fg_color": "magenta", "bg_color": "white",
                 "selected_fg_color": "bright_white", "selected_bg_color": "magenta"},
                {"id": "review", "content": "Review item",
                 "fg_color": "green", "bg_color": "black"},
                {"id": "plain", "content": "Plain item", "fg_color": "cyan"}
            ]
        }
    })
    .to_string();
    let function: SocketFunction = serde_json::from_str(&request).unwrap();
    let reply = runtime.handle_socket(function);
    assert!(reply.ok, "{:?}", reply.error);
    runtime.render();

    let theme = palette();
    assert_eq!(
        colors_of(&runtime, "Urgent item"),
        named(ColorName::BrightWhite, ColorName::Magenta)
    );
    assert_eq!(
        colors_of(&runtime, "Review item"),
        named(ColorName::Green, ColorName::Black)
    );
    assert_eq!(
        colors_of(&runtime, "Plain item"),
        (ColorName::Cyan.color(), theme.bg),
        "a color the choice leaves out comes from the box"
    );

    // A color that is not a color name is refused, naming the field, and nothing changes.
    let request = request.replace("\"green\"", "\"crimson\"");
    let error = serde_json::from_str::<SocketFunction>(&request)
        .unwrap_err()
        .to_string();
    assert!(error.contains("fg_color"), "{error}");
    assert_eq!(
        colors_of(&runtime, "Review item"),
        named(ColorName::Green, ColorName::Black)
    );
}

/// Shipped layouts that set no padding or alignment, each drawn at 80x24 without running its
/// scripts, as BoxMux drew them before boxes had either setting.
const RENDERED_LAYOUTS: [&str; 5] = [
    "chart_demo",
    "choice_overflow_demo",
    "scrollbar_test",
    "tab_click_test",
    "text_wrapping_demo",
];

#[test]
fn the_default_padding_and_alignment_draw_shipped_layouts_as_before() {
    for name in RENDERED_LAYOUTS {
        let path = std::path::PathBuf::from(format!("layouts/{}.yaml", name));
        let source = std::fs::read_to_string(&path).unwrap();
        assert!(
            !source.contains("padding") && !source.contains("content_align"),
            "{} must keep the defaults",
            path.display()
        );
        let app = crate::load_app_from_yaml(&path).unwrap();
        let ctx = AppContext::new(app, Config::new(1, false, false).unwrap());
        let (sender, events) = crossbeam_channel::unbounded();
        let mut runtime = Runtime::new(ctx, MemoryDisplay::new(80, 24), sender, events, None);
        runtime.render();
        let expected =
            std::fs::read_to_string(format!("tests/renderings/{}.80x24.txt", name)).unwrap();
        let drawn = runtime.display.rows();
        let expected: Vec<&str> = expected.lines().collect();
        assert_eq!(drawn, expected, "{}", path.display());
    }
}

/// The live panel's stack of boxes in a 36x24 pane: three text boxes around a menu.
fn panel(settings: &str) -> String {
    format!(
        r#"
app:
  layouts:
    - id: main
{settings}
      children:
        - id: status
          title: Status
          position: {{x1: "0%", y1: "0", x2: "100%", y2: "5"}}
          content: "one status line"
        - id: needs
          title: Needs you
          position: {{x1: "0%", y1: "5", x2: "100%", y2: "60%"}}
          choices:
            - id: a
              content: Restart the web service
            - id: b
              content: About this panel
        - id: detail
          title: Details
          position: {{x1: "0%", y1: "60%", x2: "100%", y2: "80%"}}
          content: "the detail"
        - id: log
          title: Log
          position: {{x1: "0%", y1: "80%", x2: "100%", y2: "100%"}}
          padding: {{left: 0}}
          content: "first\nsecond"
"#
    )
}

#[test]
fn boxes_aligned_top_left_without_top_padding_start_their_text_under_the_border() {
    let runtime = runtime(
        &panel("      content_align: top_left\n      padding: {top: 0}"),
        36,
        24,
    );
    let rows = runtime.display.rows();
    let screen = rows.join("\n");
    assert!(rows[0].contains(" Status "), "{}", screen);
    assert!(rows[1].starts_with("│ one status line "), "{}", screen);
    assert!(rows[5].contains(" Needs you "), "{}", screen);
    assert!(
        rows[6].starts_with("│ ► Restart the web service"),
        "{}",
        screen
    );
    assert!(rows[7].starts_with("│   About this panel"), "{}", screen);
    assert!(rows[14].contains(" Details "), "{}", screen);
    assert!(rows[15].starts_with("│ the detail "), "{}", screen);
    // The log's own padding has no left column; its other sides come from the layout.
    assert!(rows[18].contains(" Log "), "{}", screen);
    assert!(rows[19].starts_with("│first "), "{}", screen);
    assert!(rows[20].starts_with("│second "), "{}", screen);
    assert_eq!(find(&runtime, "Restart"), (4, 6));
}

#[test]
fn boxes_without_the_settings_center_text_that_fits() {
    let runtime = runtime(&panel(""), 36, 24);
    let rows = runtime.display.rows();
    let screen = rows.join("\n");
    // Status has four rows inside its border, Details three and Log five: each box's text is
    // centered, below an empty row. The menu starts under its border.
    assert_eq!(
        rows[1], "│                                  │",
        "{}",
        screen
    );
    assert_eq!(
        rows[2], "│         one status line          │",
        "{}",
        screen
    );
    assert_eq!(
        rows[6], "│ ► Restart the web service        │",
        "{}",
        screen
    );
    assert_eq!(
        rows[15], "│                                  │",
        "{}",
        screen
    );
    assert_eq!(
        rows[16], "│            the detail            │",
        "{}",
        screen
    );
    assert_eq!(
        rows[19], "│                                  │",
        "{}",
        screen
    );
    assert_eq!(
        rows[20], "│             first                │",
        "{}",
        screen
    );
}

#[test]
fn a_chart_is_made_for_its_padded_area_and_drawn_in_it() {
    let chart = |padding: &str| {
        format!(
            r#"
app:
  layouts:
    - id: main
      children:
        - id: chart
          position: {{x1: "0", y1: "0", x2: "29", y2: "9"}}
          content_align: center
          padding: {padding}
          chart_type: bar
          chart_data: "a,1"
"#
        )
    };
    // Twenty-eight columns inside the border: twenty-six are room enough for a chart.
    let roomy = runtime(&chart("{}"), 30, 10);
    assert!(!screen_contains(&roomy, "too small"));
    // Left with nineteen columns, it is too small, said from the padded corner.
    let narrow = runtime(&chart("{top: 2, left: 5, right: 4}"), 30, 10);
    assert_eq!(find(&narrow, "too small"), (6, 3));
}

/// A terminal box at the top left, its inside 30 columns wide, whose program is `script`.
fn terminal_box(script: &str) -> String {
    format!(
        r#"
app:
  layouts:
    - id: main
      root: true
      children:
        - id: term
          title: Terminal
          position: {{x1: "0", y1: "0", x2: "31", y2: "9"}}
          tab_order: 1
          execution_mode: Pty
          script: [{}]
"#,
        serde_json::to_string(script).unwrap()
    )
}

/// Prints `text`, then waits ([`LONG_RUNNING`]), or ends when `ends`.
fn prints(text: &str, ends: bool) -> String {
    match (cfg!(windows), ends) {
        (true, true) => format!("Write-Output '{text}'"),
        (true, false) => format!("Write-Output '{text}'; Start-Sleep 600"),
        (false, true) => format!("echo '{text}'"),
        (false, false) => format!("echo '{text}'; sleep 600"),
    }
}

const SENTENCE: &str = "one line of text that is longer than thirty columns";

/// Whether the first two rows of the box of [`terminal_box`] hold [`SENTENCE`] wrapped at
/// `width` columns.
fn sentence_wrapped_at(runtime: &Runtime<MemoryDisplay>, width: usize) -> bool {
    let row = |y: usize| -> String { runtime.display.rows()[y].chars().skip(1).collect() };
    let (first, rest) = SENTENCE.split_at(width.min(SENTENCE.len()));
    row(1).starts_with(first) && row(2).starts_with(if rest.is_empty() { "  " } else { rest })
}

#[test]
fn a_terminal_follows_its_box_while_its_corner_is_dragged() {
    let mut r = runtime(&terminal_box(&prints(SENTENCE, false)), 90, 20);
    pump_until(&mut r, "the sentence", |r| sentence_wrapped_at(r, 30));
    let run = r.terminal_run_of("term").unwrap();
    r.handle(mouse(MouseEventKind::Down(MouseButton::Left), 31, 9));
    for (x, width) in [(45, 44), (70, 69), (29, 28), (41, 40)] {
        r.handle(mouse(MouseEventKind::Drag(MouseButton::Left), x, 9));
        r.render();
        assert!(
            sentence_wrapped_at(&r, width),
            "with the corner held at {x}:\n{}",
            r.display.rows().join("\n")
        );
        let told = r.executor.get(run).unwrap().pty().unwrap().size();
        assert_eq!(usize::from(told.cols), width, "the program is told too");
    }
    r.handle(mouse(MouseEventKind::Up(MouseButton::Left), 41, 9));
}

#[test]
fn a_terminal_s_text_follows_the_size_of_the_screen() {
    let yaml = terminal_box(&prints(SENTENCE, false)).replace("x2: \"31\"", "x2: \"100%\"");
    let mut r = runtime(&yaml, 32, 20);
    pump_until(&mut r, "the sentence", |r| sentence_wrapped_at(r, 30));
    r.display.set_size(72, 20);
    r.handle(Event::Input(TermEvent::Resize(72, 20)));
    r.render();
    assert!(
        sentence_wrapped_at(&r, 70),
        "{}",
        r.display.rows().join("\n")
    );
}

#[test]
fn the_text_of_an_ended_program_follows_its_box() {
    let mut r = runtime(&terminal_box(&prints(SENTENCE, true)), 90, 20);
    pump_until(&mut r, "the program to end", |r| {
        sentence_wrapped_at(r, 30) && r.terminal_run_of("term").is_none()
    });
    r.handle(mouse(MouseEventKind::Down(MouseButton::Left), 31, 9));
    r.handle(mouse(MouseEventKind::Drag(MouseButton::Left), 70, 9));
    r.handle(mouse(MouseEventKind::Up(MouseButton::Left), 70, 9));
    r.render();
    assert!(
        sentence_wrapped_at(&r, 69),
        "{}",
        r.display.rows().join("\n")
    );
}

#[test]
fn a_terminal_scrolled_up_keeps_the_text_at_its_top_in_place_over_a_resize() {
    let script = if cfg!(windows) {
        "1..40 | ForEach-Object { \"row $_ of a text that wraps in a narrow box\" }; Start-Sleep 600"
    } else {
        "for n in $(seq 1 40); do echo \"row $n of a text that wraps in a narrow box\"; done; sleep 600"
    };
    let mut r = runtime(&terminal_box(script), 90, 20);
    pump_until(&mut r, "the last row", |r| screen_contains(r, "row 40 of"));
    for _ in 0..8 {
        r.handle(mouse(MouseEventKind::ScrollUp, 5, 5));
    }
    r.render();
    let top = |r: &Runtime<MemoryDisplay>| -> String {
        let row = r.display.rows()[1].clone();
        row.trim_matches(['│', '█', ' ']).to_string()
    };
    let reading = top(&r);
    assert!(!screen_contains(&r, "row 40 of"), "scrolled up");
    r.handle(mouse(MouseEventKind::Down(MouseButton::Left), 31, 9));
    r.handle(mouse(MouseEventKind::Drag(MouseButton::Left), 70, 9));
    r.render();
    let line = top(&r);
    assert!(
        line.contains(&reading),
        "'{reading}' was at the top, now '{line}'"
    );
    for x in [20, 31] {
        r.handle(mouse(MouseEventKind::Drag(MouseButton::Left), x, 9));
        r.render();
        let now = top(&r);
        assert!(
            line.contains(&now),
            "'{line}' was at the top, and with the corner at {x} it is '{now}'"
        );
    }
    r.handle(mouse(MouseEventKind::Up(MouseButton::Left), 31, 9));
}

/// Two text boxes side by side, a menu under them, and room for the notice at the bottom.
const TEXTS: &str = r#"
app:
  layouts:
    - id: main
      root: true
      children:
        - id: text
          title: Text
          position: {x1: "0", y1: "0", x2: "23", y2: "9"}
          tab_order: 1
          overflow_behavior: wrap
          content_align: top_left
          content: TEXT
        - id: long
          title: Long
          position: {x1: "30", y1: "0", x2: "59", y2: "9"}
          tab_order: 2
          content_align: top_left
          content: LONG
        - id: menu
          title: Menu
          position: {x1: "0", y1: "10", x2: "23", y2: "16"}
          tab_order: 3
          overflow_behavior: wrap
          choices:
            - id: first
              content: First entry of a menu that wraps
              script: ["echo ran-first"]
            - id: second
              content: Second
              script: ["echo ran-second"]
"#;

fn texts() -> Runtime<MemoryDisplay> {
    let text = [
        "alpha beta gamma delta epsilon",
        "",
        "see /usr/local/share/a.txt now",
        "a \u{1b}]8;;https://e.com\u{1b}\\linked word\u{1b}]8;;\u{1b}\\ here",
        "end",
    ];
    let long: Vec<String> = (1..=40).map(|n| format!("line {n}")).collect();
    let quoted = |text: String| serde_json::to_string(&text).unwrap();
    let yaml = TEXTS
        .replace("TEXT", &quoted(text.join("\n")))
        .replace("LONG", &quoted(long.join("\n")));
    runtime(&yaml, 70, 20)
}

fn press_at(r: &mut Runtime<MemoryDisplay>, (x, y): (u16, u16)) {
    r.handle(mouse(MouseEventKind::Down(MouseButton::Left), x, y));
}

fn drag_to(r: &mut Runtime<MemoryDisplay>, (x, y): (u16, u16)) {
    r.handle(mouse(MouseEventKind::Drag(MouseButton::Left), x, y));
}

fn release_at(r: &mut Runtime<MemoryDisplay>, (x, y): (u16, u16)) {
    r.handle(mouse(MouseEventKind::Up(MouseButton::Left), x, y));
    r.render();
}

/// Drags from the first cell of `from` on screen to the last of `to`, and returns what the
/// release copied.
fn select(r: &mut Runtime<MemoryDisplay>, from: &str, to: &str) -> Option<String> {
    r.display.clipboard = None;
    let start = find(r, from);
    let (x, y) = find(r, to);
    let end = (x + to.chars().count() as u16 - 1, y);
    press_at(r, start);
    drag_to(r, end);
    release_at(r, end);
    r.display.clipboard.clone()
}

/// The text drawn as selected, row by row.
fn highlighted(r: &Runtime<MemoryDisplay>) -> Vec<String> {
    let frame = r.display.frame.as_ref().unwrap();
    let selected = crate::render::theme::palette().selection.bg;
    (0..frame.height)
        .map(|y| {
            (0..frame.width)
                .filter_map(|x| frame.get(x, y))
                .filter(|cell| cell.style.bg == selected && !cell.is_continuation())
                .map(|cell| cell.glyph.to_string())
                .collect::<String>()
        })
        .filter(|row| !row.is_empty())
        .collect()
}

#[test]
fn a_drag_over_text_selects_it_and_the_release_copies_it_as_it_was_written() {
    let mut r = texts();
    // Over a wrap and a line break, an empty line among them, and back to front.
    let copied = select(&mut r, "beta", "see");
    assert_eq!(copied.as_deref(), Some("beta gamma delta epsilon\n\nsee"));
    assert!(screen_contains(&r, "copied 3 lines"), "the notice says so");
    assert_eq!(
        highlighted(&r).concat().replace(' ', ""),
        "betagammadeltaepsilonsee"
    );
    let (start, end) = (find(&r, "epsilon"), find(&r, "gamma"));
    press_at(&mut r, start);
    drag_to(&mut r, end);
    release_at(&mut r, end);
    assert_eq!(r.display.clipboard.as_deref(), Some("gamma delta e"));
    // A plain click copies nothing and ends the selection.
    r.display.clipboard = None;
    click(&mut r, end);
    assert_eq!(
        (r.display.clipboard.as_deref(), highlighted(&r)),
        (None, vec![])
    );
}

#[test]
fn a_drag_over_a_link_selects_its_text() {
    let mut r = texts();
    assert_eq!(
        select(&mut r, "linked", "word").as_deref(),
        Some("linked word")
    );
}

#[test]
fn a_drag_stays_in_the_box_it_began_in() {
    let mut r = texts();
    let start = find(&r, "end");
    press_at(&mut r, start);
    drag_to(&mut r, (45, 4));
    release_at(&mut r, (45, 4));
    let copied = r.display.clipboard.clone().unwrap();
    assert!(!copied.contains("line"), "{copied:?}");
}

#[test]
fn a_drag_from_a_menu_entry_selects_its_text_and_runs_nothing() {
    let mut r = texts();
    let copied = select(&mut r, "First", "wraps");
    assert_eq!(copied.as_deref(), Some("First entry of a menu that wraps"));
    let started = |r: &Runtime<MemoryDisplay>| r.executor.runs().count();
    assert_eq!(started(&r), 0, "no entry ran");
    // Let go outside of the entry, nothing runs either.
    let at = find(&r, "Second");
    press_at(&mut r, at);
    drag_to(&mut r, (at.0, at.1 - 1));
    release_at(&mut r, (at.0, at.1 - 1));
    assert_eq!(started(&r), 0);
}

#[test]
fn a_menu_entry_runs_as_the_button_comes_up_on_it_also_after_a_slip_of_one_column() {
    for slip in [0, 1] {
        let mut r = texts();
        let at = find(&r, "Second");
        press_at(&mut r, at);
        assert_eq!(r.executor.runs().count(), 0, "not on the press");
        drag_to(&mut r, (at.0 + slip, at.1));
        release_at(&mut r, (at.0 + slip, at.1));
        assert_eq!(r.executor.runs().count(), 1, "slipped {slip}");
        assert_eq!(r.display.clipboard, None);
    }
}

#[test]
fn double_and_triple_clicks_select_a_word_and_a_whole_line_and_a_drag_goes_on_by_them() {
    let mut r = texts();
    let at = find(&r, "local");
    click(&mut r, at);
    click(&mut r, at);
    assert_eq!(
        r.display.clipboard.as_deref(),
        Some("/usr/local/share/a.txt")
    );
    click(&mut r, at);
    let line = "see /usr/local/share/a.txt now";
    assert_eq!(r.display.clipboard.as_deref(), Some(line));
    // The fourth is a click again.
    click(&mut r, at);
    assert_eq!(highlighted(&r), Vec::<String>::new());

    let mut r = texts();
    let (from, to) = (find(&r, "beta"), find(&r, "amma"));
    click(&mut r, from);
    press_at(&mut r, from);
    drag_to(&mut r, to);
    release_at(&mut r, to);
    assert_eq!(r.display.clipboard.as_deref(), Some("beta gamma"));
}

#[test]
fn a_shift_click_extends_the_selection() {
    let mut r = texts();
    select(&mut r, "beta", "beta");
    let (x, y) = find(&r, "delta");
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        r.handle(Event::Input(TermEvent::Mouse(MouseEvent {
            kind,
            column: x + 4,
            row: y,
            modifiers: KeyModifiers::SHIFT,
        })));
    }
    assert_eq!(r.display.clipboard.as_deref(), Some("beta gamma delta"));
}

#[test]
fn a_drag_past_the_edge_scrolls_the_box_and_selects_on() {
    let mut r = texts();
    let start = find(&r, "line 3");
    press_at(&mut r, start);
    drag_to(&mut r, (start.0, 12));
    let mut now = Instant::now();
    // The pointer stays where it is: time alone scrolls.
    for _ in 0..60 {
        now += super::select::SCROLL_EVERY;
        r.tick(now);
    }
    r.render();
    assert!(
        screen_contains(&r, "line 40"),
        "{}",
        r.display.rows().join("\n")
    );
    release_at(&mut r, (start.0, 12));
    let copied = r.display.clipboard.clone().unwrap();
    let wanted: Vec<String> = (3..=40).map(|n| format!("line {n}")).collect();
    assert_eq!(copied, wanted.join("\n"));
    assert!(
        r.scroll_due.is_none(),
        "the box rests once the button is up"
    );
}

#[test]
fn a_wheel_turned_while_selecting_selects_on() {
    let mut r = texts();
    let start = find(&r, "line 3");
    press_at(&mut r, start);
    drag_to(&mut r, (start.0 + 5, start.1));
    r.handle(mouse(MouseEventKind::ScrollDown, start.0 + 5, start.1));
    release_at(&mut r, (start.0 + 5, start.1));
    assert_eq!(
        r.display.clipboard.as_deref(),
        Some("line 3\nline 4\nline 5\nline 6")
    );
}

#[test]
fn ctrl_c_copies_the_selection_and_all_of_the_tab_without_one_and_escape_ends_it() {
    let mut r = texts();
    select(&mut r, "gamma", "gamma");
    let ctrl_c = || key(KeyCode::Char('c'), KeyModifiers::CONTROL);
    r.display.clipboard = None;
    r.handle(ctrl_c());
    assert_eq!(r.display.clipboard.as_deref(), Some("gamma"));
    r.handle(key(KeyCode::Esc, KeyModifiers::NONE));
    r.render();
    assert_eq!(highlighted(&r), Vec::<String>::new());
    r.handle(ctrl_c());
    let all = r.display.clipboard.clone().unwrap();
    assert!(
        all.starts_with("alpha beta") && all.ends_with("end"),
        "{all:?}"
    );
}

/// Replaces the content of `box_id` as a program does over the control socket.
fn replace_content(r: &mut Runtime<MemoryDisplay>, box_id: &str, content: &str) {
    let reply = r.handle_socket(SocketFunction::ReplaceBoxContent {
        box_id: box_id.into(),
        content: content.into(),
        success: true,
        target: crate::socket::protocol::ContentTarget::Content,
    });
    assert!(reply.ok, "{:?}", reply.error);
    r.render();
}

#[test]
fn a_selection_stays_while_other_text_changes_and_ends_when_its_own_does() {
    let mut r = texts();
    select(&mut r, "line 2", "line 2");
    replace_content(&mut r, "long", "LINE 1\nline 2\nmore");
    assert_eq!(highlighted(&r), ["line 2"]);
    replace_content(&mut r, "long", "LINE 1\nline two\nmore");
    assert_eq!(highlighted(&r), Vec::<String>::new());
}

/// Part of [`SENTENCE`], over the wrap at 30 columns.
const SELECTED: &str = "line of text that is longer than thirty col";

#[test]
fn a_terminal_s_text_is_copied_as_it_was_written_and_stays_selected_over_a_resize() {
    let mut r = runtime(&terminal_box(&prints(SENTENCE, false)), 90, 20);
    pump_until(&mut r, "the sentence", |r| sentence_wrapped_at(r, 30));
    assert_eq!(
        select(&mut r, "line of", "thirty col").as_deref(),
        Some(SELECTED)
    );
    press_at(&mut r, (31, 9));
    drag_to(&mut r, (80, 9));
    release_at(&mut r, (80, 9));
    assert_eq!(highlighted(&r), [SELECTED]);
    // Ended, all of it is copied as written too: no row's blanks, no break where it wrapped.
    let mut r = runtime(&terminal_box(&prints(SENTENCE, true)), 90, 20);
    pump_until(&mut r, "the program to end", |r| {
        sentence_wrapped_at(r, 30) && r.terminal_run_of("term").is_none()
    });
    r.handle(key(KeyCode::Char('c'), KeyModifiers::CONTROL));
    assert_eq!(r.display.clipboard.as_deref(), Some(SENTENCE));
}

#[test]
fn a_terminal_holds_still_while_its_text_is_selected_and_follows_its_output_again_after() {
    let script = if cfg!(windows) {
        "1..20 | ForEach-Object { \"early $_\" }; Read-Host; 1..20 | ForEach-Object { \"late $_\" }; Start-Sleep 600"
    } else {
        "for n in $(seq 20); do echo early $n; done; read x; for n in $(seq 20); do echo late $n; done; sleep 600"
    };
    let mut r = runtime(&terminal_box(script), 90, 20);
    pump_until(&mut r, "the early lines", |r| {
        screen_contains(r, "early 20")
    });
    assert_eq!(
        select(&mut r, "early 18", "early 19").as_deref(),
        Some("early 18\nearly 19")
    );
    // The program goes on by itself: what it prints is not typed for it here.
    let run = r.terminal_run_of("term").unwrap();
    r.write_to_terminal(run, b"\r");
    pump_until(&mut r, "the late lines", |r| {
        let content = &r.ctx.app.get_muxbox_by_id("term").unwrap().streams["term/script"].content;
        content.iter().any(|row| row.starts_with("late 20"))
    });
    assert_eq!(highlighted(&r), ["early 18", "early 19"]);
    assert!(!screen_contains(&r, "late 20"));
    // A key typed for the program ends the selection, and the end shows again.
    press(&mut r, KeyCode::Char('x'));
    r.render();
    assert_eq!(highlighted(&r), Vec::<String>::new());
    assert!(
        screen_contains(&r, "late 20"),
        "{}",
        r.display.rows().join("\n")
    );
}

/// A mouse event with the modifiers `modifiers`.
#[cfg(unix)]
fn mouse_with(kind: MouseEventKind, (column, row): (u16, u16), modifiers: KeyModifiers) -> Event {
    Event::Input(TermEvent::Mouse(MouseEvent {
        kind,
        column,
        row,
        modifiers,
    }))
}

/// The terminal box of a program that takes the mouse and shows each report it gets, with the
/// focus.
#[cfg(unix)]
fn mouse_program() -> Runtime<MemoryDisplay> {
    let script =
        "stty raw -echo; printf 'some text\\r\\n\\033[?1002h\\033[?1006hready\\r\\n'; cat -v";
    let mut r = runtime(&terminal_box(script), 90, 20);
    pump_until(&mut r, "the program to take the mouse", |r| {
        let run = r.terminal_run_of("term");
        let session = run.and_then(|run| r.executor.get(run)?.pty());
        screen_contains(r, "ready") && session.is_some_and(|s| s.mouse_reporting())
    });
    r
}

#[cfg(unix)]
#[test]
fn a_program_that_takes_the_mouse_gets_every_press_drag_and_wheel() {
    let mut r = mouse_program();
    let none = KeyModifiers::NONE;
    let left = MouseButton::Left;
    r.handle(mouse_with(MouseEventKind::Down(left), (1, 1), none));
    r.handle(mouse_with(MouseEventKind::Drag(left), (4, 1), none));
    r.handle(mouse_with(MouseEventKind::Up(left), (4, 1), none));
    pump_until(&mut r, "the press, the drag and the release", |r| {
        screen_contains(r, "^[[<0;1;1M^[[<32;4;1M^[[<0;4;1")
    });
    r.handle(mouse_with(
        MouseEventKind::Down(MouseButton::Right),
        (2, 2),
        none,
    ));
    r.handle(mouse_with(
        MouseEventKind::Up(MouseButton::Right),
        (2, 2),
        none,
    ));
    r.handle(mouse_with(MouseEventKind::ScrollUp, (2, 2), none));
    let shift = KeyModifiers::SHIFT;
    r.handle(mouse_with(MouseEventKind::Down(left), (3, 3), shift));
    r.handle(mouse_with(MouseEventKind::Up(left), (3, 3), shift));
    let text = |r: &Runtime<MemoryDisplay>| -> String {
        let rows = &r.ctx.app.get_muxbox_by_id("term").unwrap().streams["term/script"].content;
        let rows = rows.iter().map(|row| crate::utils::strip_ansi_codes(row));
        rows.map(|row| row.trim_end().to_string()).collect()
    };
    pump_until(&mut r, "the other buttons", |r| {
        text(r).contains("^[[<2;2;2M^[[<2;2;2m^[[<64;2;2M^[[<4;3;3M^[[<4;3;3m")
    });
    assert_eq!(r.display.clipboard, None, "nothing was selected");
}

#[cfg(unix)]
#[test]
fn an_alt_drag_selects_over_a_program_that_takes_the_mouse_and_an_alt_click_reaches_it() {
    let mut r = mouse_program();
    let (alt, left) = (KeyModifiers::ALT, MouseButton::Left);
    let (x, y) = find(&r, "some text");
    r.handle(mouse_with(MouseEventKind::Down(left), (x, y), alt));
    r.handle(mouse_with(MouseEventKind::Drag(left), (x + 3, y), alt));
    r.handle(mouse_with(MouseEventKind::Up(left), (x + 3, y), alt));
    r.render();
    assert_eq!(r.display.clipboard.as_deref(), Some("some"));
    r.handle(mouse_with(MouseEventKind::Down(left), (x, y), alt));
    r.handle(mouse_with(MouseEventKind::Up(left), (x, y), alt));
    // The click is the first thing it gets: nothing of the drag reached it.
    pump_until(&mut r, "the click", |r| {
        screen_contains(r, "^[[<8;1;1M^[[<8;1;1m")
    });
    assert!(!screen_contains(&r, "^[[<40"));
}

#[cfg(unix)]
#[test]
fn a_drag_over_a_terminal_without_the_focus_selects_whatever_its_program_takes() {
    let mut r = mouse_program();
    r.handle(key(KeyCode::Char(']'), KeyModifiers::CONTROL));
    r.render();
    assert_eq!(select(&mut r, "some", "text").as_deref(), Some("some text"));
    assert!(!screen_contains(&r, "^[[<"));
}

/// Has Ctrl+C interrupt the programs this process starts from now on. On Windows a process may be
/// started with Ctrl+C ignored, and all it starts then ignore it as well.
#[cfg(windows)]
fn let_ctrl_c_interrupt() {
    #[link(name = "kernel32")]
    extern "system" {
        fn SetConsoleCtrlHandler(handler: *const std::ffi::c_void, add: i32) -> i32;
    }
    // SAFETY: with no handler named, the call sets a flag of this process and reads no memory.
    let set = unsafe { SetConsoleCtrlHandler(std::ptr::null(), 0) };
    assert_ne!(set, 0, "{}", std::io::Error::last_os_error());
}

#[test]
fn ctrl_c_in_a_running_terminal_reaches_its_program_with_text_selected() {
    #[cfg(windows)]
    let_ctrl_c_interrupt();
    let mut r = runtime(&terminal_box(&prints(SENTENCE, false)), 90, 20);
    pump_until(&mut r, "the sentence", |r| sentence_wrapped_at(r, 30));
    select(&mut r, "line", "line");
    r.display.clipboard = None;
    r.handle(key(KeyCode::Char('c'), KeyModifiers::CONTROL));
    pump_until(&mut r, "the program to be interrupted", |r| {
        r.terminal_run_of("term").is_none()
    });
    assert_eq!(r.display.clipboard, None);
}

#[test]
fn today_s_presses_and_drags_outside_of_text_do_what_they_did() {
    let position =
        |r: &Runtime<MemoryDisplay>, id: &str| r.ctx.app.get_muxbox_by_id(id).unwrap().position;
    // Every press focuses its box.
    for (at, id) in [
        ((2, 0), "text"),
        ((1, 3), "text"),
        ((40, 0), "long"),
        ((1, 15), "menu"),
    ] {
        let mut r = texts();
        click(&mut r, at);
        assert_eq!(focused(&r), [id], "pressed at {at:?}");
        assert_eq!(r.display.clipboard, None);
    }
    // The title row moves the box and the corner resizes it.
    let mut r = texts();
    let before = position(&r, "text");
    press_at(&mut r, (2, 0));
    drag_to(&mut r, (5, 1));
    release_at(&mut r, (5, 1));
    let moved = position(&r, "text");
    assert_eq!(
        (moved.x1.to_string(), moved.y1.to_string()),
        ("3".into(), "1".into())
    );
    let mut r = texts();
    press_at(&mut r, (23, 9));
    drag_to(&mut r, (26, 9));
    release_at(&mut r, (26, 9));
    assert_eq!(position(&r, "text").x2.to_string(), "26");
    assert_eq!(position(&r, "text").x1, before.x1);
    // The scrollbar's knob is dragged and its track jumped on.
    let mut r = texts();
    press_at(&mut r, (59, 1));
    drag_to(&mut r, (59, 9));
    release_at(&mut r, (59, 9));
    assert!(screen_contains(&r, "line 40"));
    let mut r = texts();
    click(&mut r, (59, 8));
    assert!(
        !screen_contains(&r, "line 1 "),
        "{}",
        r.display.rows().join("\n")
    );
    // Nothing above selected or copied anything.
    assert_eq!(
        (r.display.clipboard.as_deref(), highlighted(&r)),
        (None, vec![])
    );
}

/// A script that puts what it reads on its standard input in the file `sent`, whole.
#[cfg(unix)]
const KEEP_INPUT: &str = "cat > sent.part && mv sent.part sent";
#[cfg(windows)]
const KEEP_INPUT: &str = "$t = [Console]::In.ReadToEnd(); [IO.File]::WriteAllText(\"$pwd/sent.part\", $t); Move-Item sent.part sent -Force";

/// A text field over a second box, in a configuration of its own folder.
struct FieldRig {
    dir: tempfile::TempDir,
    r: Runtime<MemoryDisplay>,
}

impl FieldRig {
    /// A field with the settings `settings` beside its script, which runs in the rig's folder.
    fn new(script: &str, settings: &str) -> FieldRig {
        Self::in_folder(tempfile::tempdir().unwrap(), script, settings)
    }

    fn in_folder(dir: tempfile::TempDir, script: &str, settings: &str) -> FieldRig {
        let folder = dir.path().display().to_string();
        let cd = if cfg!(windows) {
            format!("Set-Location '{folder}'")
        } else {
            format!("cd '{folder}'")
        };
        let yaml = format!(
            r#"
app:
  layouts:
    - id: main
      root: true
      children:
        - id: note
          title: Note
          position: {{x1: "0", y1: "0", x2: "43", y2: "7"}}
          tab_order: 1
          text_field:
            script: {}
            {settings}
        - id: other
          title: Other
          position: {{x1: "0", y1: "10", x2: "43", y2: "15"}}
          tab_order: 2
          content: other text
"#,
            serde_json::to_string(&[cd.as_str(), script]).unwrap()
        );
        let app = load_app_from_str(&yaml, "test.yaml").expect("test configuration loads");
        let ctx = AppContext::new(app, Config::new(1, false, false).unwrap())
            .with_yaml_path(dir.path().join("app.yaml"));
        let (sender, events) = crossbeam_channel::unbounded();
        let mut r = Runtime::new(ctx, MemoryDisplay::new(60, 20), sender, events, None);
        r.activate_layout_runs();
        r.render();
        FieldRig { dir, r }
    }

    fn text(&self) -> String {
        let state = self.r.field_state("note").unwrap();
        state["text"].as_str().unwrap().to_string()
    }

    fn sending(&self) -> bool {
        self.r.field_state("note").unwrap()["sending"] == true
    }

    fn type_text(&mut self, text: &str) {
        for c in text.chars() {
            self.r.handle(key(KeyCode::Char(c), KeyModifiers::NONE));
        }
        self.r.render();
    }

    fn key(&mut self, code: KeyCode, modifiers: KeyModifiers) {
        self.r.handle(key(code, modifiers));
        self.r.render();
    }

    fn paste(&mut self, text: &str) {
        self.r
            .handle(Event::Input(TermEvent::Paste(text.to_string())));
        self.r.render();
    }

    fn file(&self, name: &str) -> Option<String> {
        std::fs::read_to_string(self.dir.path().join(name)).ok()
    }

    /// Waits for the script the text was sent to, and returns what it read.
    fn sent(&mut self) -> String {
        pump_until(&mut self.r, "the text to be sent", |r| {
            r.executor.runs().count() == 0
        });
        self.file("sent").expect("the script kept what it read")
    }
}

const NONE: KeyModifiers = KeyModifiers::NONE;
const CTRL: KeyModifiers = KeyModifiers::CONTROL;
const SHIFT: KeyModifiers = KeyModifiers::SHIFT;
const ALT: KeyModifiers = KeyModifiers::ALT;

#[test]
fn text_typed_over_several_lines_is_sent_whole_by_enter_and_the_field_is_empty_again() {
    let mut f = FieldRig::new(KEEP_INPUT, "");
    f.type_text("first q");
    f.key(KeyCode::Char('j'), CTRL);
    f.type_text("second");
    f.key(KeyCode::Enter, ALT);
    f.key(KeyCode::Enter, SHIFT);
    f.type_text("é日本 :");
    assert!(!f.r.quit, "q is a letter here");
    assert_eq!(f.text(), "first q\nsecond\n\né日本 :");
    f.key(KeyCode::Enter, NONE);
    assert!(f.sending());
    // While it is on its way it is not edited.
    f.type_text("x");
    assert_eq!(f.text(), "first q\nsecond\n\né日本 :");
    assert_eq!(f.sent(), "first q\nsecond\n\né日本 :");
    assert_eq!((f.text().as_str(), f.sending()), ("", false));
}

/// Each key that moves, selects or deletes in a field, from a text with the cursor at `|`.
#[test]
fn each_key_of_a_field_does_what_the_help_says() {
    use KeyCode::*;
    let text = "one two\nthree four\nfive";
    // The cursor starts after "three ", at byte 14.
    for (code, modifiers, expected) in [
        (Left, NONE, "one two\nthree| four\nfive"),
        (Right, NONE, "one two\nthree f|our\nfive"),
        (Up, NONE, "one tw|o\nthree four\nfive"),
        (Down, NONE, "one two\nthree four\nfive|"),
        (Home, NONE, "one two\n|three four\nfive"),
        (End, NONE, "one two\nthree four|\nfive"),
        (Char('a'), CTRL, "one two\n|three four\nfive"),
        (Char('e'), CTRL, "one two\nthree four|\nfive"),
        (Home, CTRL, "|one two\nthree four\nfive"),
        (End, CTRL, "one two\nthree four\nfive|"),
        (PageUp, NONE, "one tw|o\nthree four\nfive"),
        (PageDown, NONE, "one two\nthree four\nfive|"),
        (Left, CTRL, "one two\n|three four\nfive"),
        (Right, CTRL, "one two\nthree four|\nfive"),
        (Left, ALT, "one two\n|three four\nfive"),
        (Right, ALT, "one two\nthree four|\nfive"),
        (Char('b'), ALT, "one two\n|three four\nfive"),
        (Char('f'), ALT, "one two\nthree four|\nfive"),
        (Backspace, NONE, "one two\nthree|four\nfive"),
        (Delete, NONE, "one two\nthree |our\nfive"),
        (Backspace, CTRL, "one two\n|four\nfive"),
        (Backspace, ALT, "one two\n|four\nfive"),
        (Char('h'), CTRL, "one two\n|four\nfive"),
        (Char('w'), CTRL, "one two\n|four\nfive"),
        (Delete, CTRL, "one two\nthree |\nfive"),
        (Char('d'), ALT, "one two\nthree |\nfive"),
        (Char('u'), CTRL, "one two\n|four\nfive"),
        (Char('k'), CTRL, "one two\nthree |\nfive"),
        (Char('j'), CTRL, "one two\nthree \n|four\nfive"),
        (Left, SHIFT, "one two\nthree[| ]four\nfive"),
        (Down, SHIFT, "one two\nthree [four\nfive|]"),
        (Home, SHIFT, "one two\n[|three ]four\nfive"),
    ] {
        let mut f = FieldRig::new(KEEP_INPUT, "");
        f.paste(text);
        f.key(Home, CTRL);
        f.key(Down, NONE);
        f.key(Right, CTRL);
        f.key(Right, NONE);
        f.key(code, modifiers);
        let muxbox = f.r.ctx.app.get_muxbox_by_id("note").unwrap();
        let editor = &muxbox.field().unwrap().editor;
        let mut marked = editor.text().to_string();
        let cursor = editor.cursor();
        let range = editor.selection().unwrap_or(cursor..cursor);
        let marks = match (range.is_empty(), cursor == range.start) {
            (true, _) => ("|", ""),
            (false, true) => ("[|", "]"),
            (false, false) => ("[", "|]"),
        };
        marked.insert_str(range.end, marks.1);
        marked.insert_str(range.start, marks.0);
        assert_eq!(marked, expected, "{code:?} with {modifiers:?}");
    }
}

#[test]
fn undo_cut_and_copy_by_key() {
    let mut f = FieldRig::new(KEEP_INPUT, "");
    f.type_text("one two");
    f.key(KeyCode::Char('z'), CTRL);
    assert_eq!(f.text(), "one ");
    f.key(KeyCode::Char('y'), CTRL);
    assert_eq!(f.text(), "one two");
    f.key(KeyCode::Char('c'), CTRL);
    assert_eq!(f.r.display.clipboard.as_deref(), Some("one two"));
    f.key(KeyCode::Left, CTRL | SHIFT);
    f.key(KeyCode::Char('x'), CTRL);
    assert_eq!(f.r.display.clipboard.as_deref(), Some("two"));
    assert_eq!(f.text(), "one ");
    f.key(KeyCode::Char('_'), CTRL);
    assert_eq!(f.text(), "one two");
}

#[test]
fn a_paste_of_many_lines_goes_in_whole_as_one_change_and_sends_nothing() {
    let mut f = FieldRig::new(KEEP_INPUT, "");
    f.type_text("> ");
    f.paste("one\r\ntwo\n\tthree\n");
    assert_eq!(f.text(), "> one\ntwo\n\tthree\n");
    assert!(!f.sending());
    f.key(KeyCode::Char('z'), CTRL);
    assert_eq!(f.text(), "> ");
}

/// The presses and releases of the keys that type `text`, as a console reports a paste.
fn keys_of(text: &str) -> Vec<TermEvent> {
    let press = |c: char| {
        let (code, modifiers) = match c {
            '\n' => (KeyCode::Enter, NONE),
            '\t' => (KeyCode::Tab, NONE),
            '@' => (KeyCode::Char(c), CTRL | ALT),
            c if c.is_uppercase() => (KeyCode::Char(c), SHIFT),
            c => (KeyCode::Char(c), NONE),
        };
        let mut release = KeyEvent::new(code, modifiers);
        release.kind = crossterm::event::KeyEventKind::Release;
        [
            TermEvent::Key(KeyEvent::new(code, modifiers)),
            TermEvent::Key(release),
        ]
    };
    text.chars().flat_map(press).collect()
}

#[test]
fn keys_that_come_in_one_burst_are_a_paste_in_a_field_and_keys_anywhere_else() {
    let mut f = FieldRig::new(KEEP_INPUT, "");
    f.r.handle(Event::Burst(keys_of("First@line\n\tsecond")));
    // The end of a long paste may come by itself.
    f.r.handle(Event::Burst(keys_of("\n")));
    assert_eq!(f.text(), "First@line\n\tsecond\n");
    assert!(!f.sending());
    // A key by itself is a key: Enter sends.
    f.r.last_paste = None;
    f.r.handle(Event::Burst(keys_of("\n")));
    assert!(f.sending());
    f.sent();
    // In any other box each is the key it is.
    f.key(KeyCode::Tab, NONE);
    f.r.handle(Event::Burst(keys_of("abq")));
    assert!(f.r.quit);
}

#[cfg(unix)]
#[test]
fn a_line_and_its_enter_that_come_together_go_on_running_it_in_a_terminal() {
    let script = "read line; echo \"got <$line>\"; sleep 600";
    let mut r = runtime(&terminal_box(script), 90, 20);
    pump_until(&mut r, "the terminal", |r| {
        r.terminal_run_of("term").is_some()
    });
    r.handle(Event::Burst(keys_of("make all\n")));
    pump_until(&mut r, "the line to be read", |r| {
        screen_contains(r, "got <make all>")
    });
}

#[test]
fn twenty_thousand_characters_are_edited_and_reach_the_script_whole() {
    let mut f = FieldRig::new(KEEP_INPUT, "");
    let text: String = (0..20_000)
        .map(|n| match n % 50 {
            49 => '\n',
            n if n % 7 == 6 => ' ',
            n if n % 11 == 3 => 'é',
            n => (b'a' + (n % 26) as u8) as char,
        })
        .collect();
    f.paste(&text);
    let started = Instant::now();
    for _ in 0..50 {
        f.key(KeyCode::Char('x'), NONE);
        f.key(KeyCode::Backspace, NONE);
    }
    // Generous: a loaded machine draws slowly. A field that took a second a key would fail.
    assert!(
        started.elapsed() < Duration::from_secs(50),
        "{:?}",
        started.elapsed()
    );
    f.type_text("END");
    f.key(KeyCode::Enter, NONE);
    assert_eq!(f.sent(), format!("{text}END"));
}

#[test]
fn a_failed_send_keeps_the_text_and_says_why() {
    let fail = if cfg!(windows) {
        "[Console]::Error.WriteLine('the queue is closed'); exit 3"
    } else {
        "echo 'the queue is closed' >&2; exit 3"
    };
    let mut f = FieldRig::new(fail, "draft: kept.txt");
    f.type_text("an answer");
    f.key(KeyCode::Enter, NONE);
    pump_until(&mut f.r, "the script to fail", |r| {
        r.executor.runs().count() == 0
    });
    assert!(screen_contains(&f.r, "not sent: the queue is closed"));
    assert_eq!((f.text().as_str(), f.sending()), ("an answer", false));
    assert_eq!(f.file("kept.txt").as_deref(), Some("an answer"));
    f.type_text("!");
    assert_eq!(f.text(), "an answer!");
}

#[test]
fn a_blank_text_is_not_sent_and_says_so() {
    let mut f = FieldRig::new(KEEP_INPUT, "");
    f.type_text("  ");
    f.key(KeyCode::Enter, NONE);
    assert!(!f.sending());
    assert!(screen_contains(&f.r, "the text is blank"));
}

#[test]
fn a_draft_is_on_disk_as_it_is_shown_and_is_read_again_and_goes_once_it_is_sent() {
    let mut f = FieldRig::new(KEEP_INPUT, "draft: drafts/a.txt");
    f.type_text("half an\u{e9}");
    // Nothing is told to stop: BoxMux could be killed here.
    assert_eq!(f.file("drafts/a.txt").as_deref(), Some("half an\u{e9}"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let path = f.dir.path().join("drafts/a.txt");
        let mode = std::fs::metadata(path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600, "its owner alone reads it");
    }
    let FieldRig { dir, r } = f;
    drop(r);
    let mut f = FieldRig::in_folder(dir, KEEP_INPUT, "draft: drafts/a.txt");
    assert_eq!(f.text(), "half an\u{e9}");
    assert!(screen_contains(&f.r, "half an\u{e9}"));
    f.type_text(" answer");
    f.key(KeyCode::Enter, NONE);
    assert_eq!(f.sent(), "half an\u{e9} answer");
    assert_eq!(f.file("drafts/a.txt"), None);
    let left = std::fs::read_dir(f.dir.path().join("drafts"))
        .unwrap()
        .count();
    assert_eq!(left, 0, "nothing is left beside it");
}

#[test]
fn a_draft_that_cannot_be_read_is_never_written_over() {
    let dir = tempfile::tempdir().unwrap();
    let bytes = [b'a', 0xff, b'b'];
    std::fs::write(dir.path().join("kept.txt"), bytes).unwrap();
    let mut f = FieldRig::in_folder(dir, KEEP_INPUT, "draft: kept.txt");
    assert!(screen_contains(&f.r, "cannot read the draft"));
    f.type_text("typed");
    f.paste("pasted");
    f.key(KeyCode::Enter, NONE);
    assert_eq!(f.text(), "");
    assert_eq!(std::fs::read(f.dir.path().join("kept.txt")).unwrap(), bytes);
}

#[test]
fn a_replaced_box_keeps_the_text_of_its_field_and_another_draft_brings_its_own() {
    let mut f = FieldRig::new(KEEP_INPUT, "draft: a.txt");
    std::fs::write(f.dir.path().join("b.txt"), "the other").unwrap();
    f.type_text("mine");
    f.key(KeyCode::Left, NONE);
    let replace = |f: &mut FieldRig, draft: &str| {
        let json = format!(
            r#"{{"id": "note", "title": "Again", "position": {{"x1": "0", "y1": "0", "x2": "43", "y2": "7"}},
                "text_field": {{"script": ["cat"], "draft": "{draft}"}}}}"#
        );
        let reply = f.r.handle_socket(SocketFunction::ReplaceBox {
            box_id: "note".into(),
            new_box: json.parse().unwrap(),
        });
        assert!(reply.ok, "{:?}", reply.error);
        f.r.render();
    };
    replace(&mut f, "a.txt");
    f.type_text("X");
    assert_eq!(f.text(), "minXe", "the cursor is kept too");
    replace(&mut f, "b.txt");
    assert_eq!(f.text(), "the other");
    assert_eq!(f.file("a.txt").as_deref(), Some("minXe"));
    replace(&mut f, "a.txt");
    assert_eq!(f.text(), "minXe");
}

#[test]
fn a_press_puts_the_cursor_and_a_drag_selects_what_typing_replaces() {
    let mut f = FieldRig::new(KEEP_INPUT, "");
    f.paste("one two three");
    let at = find(&f.r, "two");
    click(&mut f.r, at);
    f.type_text("<");
    assert_eq!(f.text(), "one <two three");
    let (from, to) = (find(&f.r, "two"), find(&f.r, "three"));
    press_at(&mut f.r, from);
    drag_to(&mut f.r, to);
    release_at(&mut f.r, to);
    assert_eq!(highlighted(&f.r), ["two "]);
    assert_eq!(
        f.r.display.clipboard, None,
        "a field copies when it is asked to"
    );
    f.type_text("2");
    assert_eq!(f.text(), "one <2three");
    // A double click takes the word and a triple one the line.
    let at = find(&f.r, "one");
    f.r.last_press = None;
    click(&mut f.r, at);
    click(&mut f.r, at);
    assert_eq!(highlighted(&f.r), ["one"]);
    click(&mut f.r, at);
    assert_eq!(highlighted(&f.r), ["one <2three"]);
}

#[test]
fn a_field_shows_its_cursor_as_its_text_grows_and_its_size_changes() {
    let mut f = FieldRig::new(KEEP_INPUT, "");
    f.paste(&"word ".repeat(100));
    f.type_text("END");
    assert!(screen_contains(&f.r, "END"));
    let end = find(&f.r, "END");
    assert_eq!(
        f.r.display.cursor,
        Some((end.0 + 3, end.1)),
        "composed input goes there"
    );
    press_at(&mut f.r, (43, 7));
    for corner in [(20, 5), (50, 4), (43, 7)] {
        drag_to(&mut f.r, corner);
        f.r.render();
        assert!(
            screen_contains(&f.r, "END"),
            "{}",
            f.r.display.rows().join("\n")
        );
    }
    release_at(&mut f.r, (43, 7));
    f.key(KeyCode::Home, CTRL);
    assert!(!screen_contains(&f.r, "END"));
}

#[test]
fn the_field_says_how_to_send_start_a_line_and_leave_and_ctrl_bracket_leaves_it() {
    let mut f = FieldRig::new(KEEP_INPUT, "placeholder: Write here");
    assert!(screen_contains(&f.r, "Write here"));
    assert!(screen_contains(&f.r, "Enter sends · Ctrl+J: new line"));
    assert!(f.r.display.keys_told_apart, "so Shift+Enter is not Enter");
    f.type_text("kept");
    assert!(!screen_contains(&f.r, "Write here"));
    f.key(KeyCode::Char(']'), CTRL);
    assert_eq!(focused(&f.r), ["other"]);
    assert!(!screen_contains(&f.r, "Enter sends"));
    assert!(!f.r.display.keys_told_apart);
    f.key(KeyCode::Tab, SHIFT);
    f.key(KeyCode::Tab, NONE);
    assert_eq!(f.text(), "kept", "Tab moves the focus and types nothing");
}

#[test]
fn another_submit_key_sends_and_enter_starts_a_line() {
    let mut f = FieldRig::new(KEEP_INPUT, "submit_key: Ctrl+s");
    f.type_text("one");
    f.key(KeyCode::Enter, NONE);
    f.type_text("two");
    assert!(screen_contains(&f.r, "Ctrl+s sends · Enter: new line"));
    f.key(KeyCode::Char('s'), CTRL);
    assert_eq!(f.sent(), "one\ntwo");
}

#[test]
fn the_socket_reads_sets_and_sends_a_field_and_tells_it_was_sent() {
    let mut f = FieldRig::new(KEEP_INPUT, "");
    let events = f.r.subscribers.subscribe(16);
    let ask = |f: &mut FieldRig, function| f.r.handle_socket(function);
    let id = || "note".to_string();
    let reply = ask(&mut f, SocketFunction::SubmitTextField { box_id: id() });
    assert!(reply.error.unwrap().contains("the text is blank"));
    let text = "two\nlines".to_string();
    let set = SocketFunction::SetTextField {
        box_id: id(),
        text: text.clone(),
    };
    assert!(ask(&mut f, set).ok);
    let reply = ask(&mut f, SocketFunction::QueryTextField { box_id: id() });
    assert_eq!(
        reply.result,
        Some(serde_json::json!({"text": "two\nlines", "sending": false}))
    );
    assert!(ask(&mut f, SocketFunction::SubmitTextField { box_id: id() }).ok);
    let set = SocketFunction::SetTextField {
        box_id: id(),
        text: "late".into(),
    };
    assert!(ask(&mut f, set).error.unwrap().contains("is being sent"));
    assert_eq!(f.sent(), text);
    let told: Vec<Notification> = events.try_iter().collect();
    assert!(
        matches!(&told[0], Notification::TextSubmitted { box_id, text } if box_id == "note" && text == "two\nlines"),
        "{told:?}"
    );
    assert!(
        matches!(&told[1], Notification::ProcessEnded { .. }),
        "{told:?}"
    );
    let reply = ask(
        &mut f,
        SocketFunction::QueryTextField {
            box_id: "other".into(),
        },
    );
    assert!(reply.error.unwrap().contains("has no text_field"));
}
