//! Text fields as they run: the keys, the mouse and pastes that edit one, its draft on disk, and
//! sending its text to its script.

use super::executor::RunSpec;
use super::keys::{check_key_name, key_matches, key_name};
use super::{Drag, Runtime};
use crate::model::common::ExecutionMode;
use crate::model::field::Field;
use crate::model::stream::{RunId, RunOrigin, StreamStatus};
use crate::render::box_view::percent_for_offset;
use crate::runtime::display::Display;
use crate::socket::protocol::Notification;
use crate::text_field::{Motion, Unit};
use crate::MuxBox;
use crossterm::event::{Event as TermEvent, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use std::fs;
use std::io::{self, Write};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Key presses that come together, and how many of them make a paste: more than anyone types in
/// the time the terminal's events are read in.
const PASTED_KEYS: usize = 3;
/// How soon after such keys the next ones are the rest of the same paste.
const PASTE_GOES_ON: Duration = Duration::from_millis(50);

/// What a key does in a text field.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Act {
    Submit,
    Insert(String),
    Go(Motion, bool),
    Delete(Motion),
    Undo,
    Redo,
    Copy,
    Cut,
}

/// What `key` does in a field whose text `submit_key` sends. `None` when the field has no use
/// for it: it then does what it does in any box.
fn act_of(key: &KeyEvent, submit_key: &str) -> Option<Act> {
    if key_name(key).is_some_and(|name| key_matches(submit_key, &name)) {
        return Some(Act::Submit);
    }
    let held = |modifiers| key.modifiers.contains(modifiers);
    let (ctrl, alt) = (held(KeyModifiers::CONTROL), held(KeyModifiers::ALT));
    let (shift, command) = (held(KeyModifiers::SHIFT), held(KeyModifiers::SUPER));
    let by_word = ctrl || alt;
    let go = |motion| Some(Act::Go(motion, shift));
    match key.code {
        KeyCode::Enter => Some(Act::Insert("\n".into())),
        KeyCode::Left if command => go(Motion::RowStart),
        KeyCode::Right if command => go(Motion::RowEnd),
        KeyCode::Left if by_word => go(Motion::WordLeft),
        KeyCode::Right if by_word => go(Motion::WordRight),
        KeyCode::Left => go(Motion::Left),
        KeyCode::Right => go(Motion::Right),
        KeyCode::Up if command => go(Motion::Start),
        KeyCode::Down if command => go(Motion::End),
        KeyCode::Up => go(Motion::Up),
        KeyCode::Down => go(Motion::Down),
        KeyCode::PageUp => go(Motion::PageUp),
        KeyCode::PageDown => go(Motion::PageDown),
        KeyCode::Home if ctrl => go(Motion::Start),
        KeyCode::End if ctrl => go(Motion::End),
        KeyCode::Home => go(Motion::RowStart),
        KeyCode::End => go(Motion::RowEnd),
        KeyCode::Backspace if command => Some(Act::Delete(Motion::LineStart)),
        KeyCode::Backspace if by_word => Some(Act::Delete(Motion::WordLeft)),
        KeyCode::Backspace => Some(Act::Delete(Motion::Left)),
        KeyCode::Delete if by_word => Some(Act::Delete(Motion::WordRight)),
        KeyCode::Delete => Some(Act::Delete(Motion::Right)),
        // The keys that type a character with AltGr are reported with Ctrl and Alt.
        KeyCode::Char(c) if ctrl == alt && !command => Some(Act::Insert(c.to_string())),
        KeyCode::Char(c) if ctrl => match c.to_ascii_lowercase() {
            'j' => Some(Act::Insert("\n".into())),
            'a' => go(Motion::RowStart),
            'e' => go(Motion::RowEnd),
            // Terminals send Ctrl+Backspace as Ctrl+H.
            'h' | 'w' => Some(Act::Delete(Motion::WordLeft)),
            'u' => Some(Act::Delete(Motion::LineStart)),
            'k' => Some(Act::Delete(Motion::LineEnd)),
            'z' if shift || c == 'Z' => Some(Act::Redo),
            'z' | '_' => Some(Act::Undo),
            'y' => Some(Act::Redo),
            'c' => Some(Act::Copy),
            'x' => Some(Act::Cut),
            _ => None,
        },
        KeyCode::Char(c) if alt => match c.to_ascii_lowercase() {
            'b' => go(Motion::WordLeft),
            'f' => go(Motion::WordRight),
            'd' => Some(Act::Delete(Motion::WordRight)),
            _ => None,
        },
        KeyCode::Char(c) => match c.to_ascii_lowercase() {
            'z' if shift || c == 'Z' => Some(Act::Redo),
            'z' => Some(Act::Undo),
            'c' => Some(Act::Copy),
            'x' => Some(Act::Cut),
            _ => None,
        },
        _ => None,
    }
}

/// Checks the key a configuration names to send a field's text with: a key there is, that does
/// not type a character and has no other use the field cannot do without.
pub fn check_submit_key(name: &str) -> Result<(), String> {
    check_key_name(name)?;
    let named = |key: &str| key_matches(name, key);
    if name.trim().chars().count() == 1 || named("Space") {
        return Err("a key that types a character cannot send the text".into());
    }
    for (key, use_) in [
        ("Ctrl+j", "starts a new line"),
        ("Ctrl+]", "leaves the field"),
        ("Tab", "moves the focus"),
        ("Shift+Tab", "moves the focus"),
        ("Backspace", "erases"),
        ("Delete", "erases"),
    ] {
        if named(key) {
            return Err(format!("{} {} and cannot send the text", key, use_));
        }
    }
    Ok(())
}

/// The text of `events` when they are the presses of keys that type characters alone.
fn typed_text(events: &[TermEvent]) -> Option<(String, usize)> {
    let mut text = String::new();
    let mut presses = 0;
    for event in events {
        let TermEvent::Key(key) = event else {
            return None;
        };
        if key.kind == KeyEventKind::Release {
            continue;
        }
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        if ctrl != key.modifiers.contains(KeyModifiers::ALT) {
            return None;
        }
        text.push(match key.code {
            KeyCode::Char(c) => c,
            KeyCode::Enter => '\n',
            KeyCode::Tab => '\t',
            _ => return None,
        });
        presses += 1;
    }
    Some((text, presses))
}

/// The width and height of a box's field, in cells of text.
struct Size {
    columns: usize,
    rows: usize,
}

impl<D: Display> Runtime<D> {
    /// The focused box, when its visible tab is a text field.
    pub(super) fn focused_field(&self) -> Option<String> {
        let box_id = self.focused_box_id()?;
        self.shows_field(&box_id).then_some(box_id)
    }

    /// Whether the visible tab of `box_id` is its text field.
    pub(super) fn shows_field(&self, box_id: &str) -> bool {
        let muxbox = self.ctx.app.get_muxbox_by_id(box_id);
        muxbox
            .and_then(|muxbox| muxbox.get_selected_stream())
            .is_some_and(|stream| stream.field.is_some())
    }

    fn field_mut(&mut self, box_id: &str) -> Option<&mut Field> {
        self.ctx.app.get_muxbox_by_id_mut(box_id)?.field_mut()
    }

    fn field_size(&mut self, box_id: &str) -> Size {
        let area = self.view_of(box_id).and_then(|v| v.body).map(|b| b.area);
        Size {
            columns: area.map_or(1, |area| area.width().saturating_sub(1)),
            rows: area.map_or(1, |area| area.height()),
        }
    }

    /// What the key does in the focused field `box_id`. Returns whether the field had a use for
    /// it.
    pub(super) fn field_key(&mut self, box_id: &str, key: &KeyEvent) -> bool {
        let Some(field) = self.field_mut(box_id) else {
            return false;
        };
        let Some(act) = act_of(key, field.settings.submit_key()) else {
            return false;
        };
        let size = self.field_size(box_id);
        match act {
            Act::Submit => {
                if let Err(e) = self.submit_field(box_id) {
                    self.notify(e, true);
                }
            }
            Act::Insert(text) => self.edit_field(box_id, |field| {
                field.editor.insert(&text, false);
                true
            }),
            Act::Delete(motion) => {
                self.edit_field(box_id, |field| field.editor.delete(motion, size.columns))
            }
            Act::Undo => self.edit_field(box_id, |field| field.editor.undo()),
            Act::Redo => self.edit_field(box_id, |field| field.editor.redo()),
            Act::Go(motion, select) => {
                if let Some(field) = self.field_mut(box_id) {
                    field.editor.go(motion, select, size.columns, size.rows);
                    field.reveal = true;
                }
            }
            Act::Copy | Act::Cut => {
                let selected = self.field_mut(box_id).and_then(|field| {
                    let selected = field.editor.selected_text().map(str::to_string);
                    let all = act == Act::Copy && !field.editor.text().is_empty();
                    selected.or_else(|| all.then(|| field.editor.text().to_string()))
                });
                if let Some(text) = selected {
                    self.copy_text(&text);
                    if act == Act::Cut {
                        self.edit_field(box_id, |field| field.editor.delete(Motion::Left, 1));
                    }
                }
            }
        }
        self.dirty = true;
        true
    }

    /// Changes the text of `box_id`'s field with `change`, which says whether it did, unless
    /// the field takes no text now.
    fn edit_field(&mut self, box_id: &str, change: impl FnOnce(&mut Field) -> bool) {
        let Some(field) = self.field_mut(box_id) else {
            return;
        };
        if !field.takes_text() {
            return;
        }
        if change(field) {
            field.unsaved = true;
        }
        field.reveal = true;
        self.dirty = true;
    }

    /// Puts pasted `text` in the focused field. Returns whether a field has the focus.
    pub(super) fn paste_into_field(&mut self, text: &str) -> bool {
        let Some(box_id) = self.focused_field() else {
            return false;
        };
        self.edit_field(&box_id, |field| {
            field.editor.insert(text, true);
            true
        });
        true
    }

    /// Terminal events that came together. On a console without bracketed paste a paste is the
    /// presses of its characters: in a text field enough of them at once are a paste, whose line
    /// breaks send nothing. Anywhere else each is the key it is.
    pub(super) fn handle_burst(&mut self, events: Vec<TermEvent>) {
        let now = Instant::now();
        let goes_on = self
            .last_paste
            .is_some_and(|last| now.duration_since(last) <= PASTE_GOES_ON);
        if self.confirmation.is_none() && self.focused_field().is_some() {
            if let Some((text, presses)) = typed_text(&events) {
                if presses >= PASTED_KEYS || goes_on {
                    // Releases alone, as of a paste's last key, do not make it last.
                    if presses > 0 {
                        self.last_paste = Some(now);
                        self.paste_into_field(&text);
                    }
                    return;
                }
            }
        }
        for event in events {
            self.handle_input(event);
        }
    }

    /// The place in the text of `box_id`'s field nearest to the screen's cell (`x`, `y`).
    fn field_place(&mut self, box_id: &str, x: u16, y: u16) -> Option<usize> {
        let body = self.view_of(box_id)?.body?;
        let columns = body.area.width().saturating_sub(1);
        let column = usize::from(x).saturating_sub(body.area.left());
        let row = usize::from(y).clamp(body.area.top(), body.area.bottom()) - body.area.top();
        let editor = &self.field_mut(box_id)?.editor;
        Some(editor.place_at(row + body.offset_y, column, columns))
    }

    /// A left press on the field of `box_id`: puts the cursor there, or selects up to there with
    /// Shift held, and selects a word or a line when it is the second or the third.
    pub(super) fn press_field(&mut self, box_id: &str, x: u16, y: u16, modifiers: KeyModifiers) {
        let count = self.count_press(x, y);
        self.clear_selection();
        let Some(at) = self.field_place(box_id, x, y) else {
            return;
        };
        let Some(field) = self.field_mut(box_id) else {
            return;
        };
        let unit = match count {
            1 => Unit::Character,
            2 => Unit::Word,
            _ => Unit::Line,
        };
        let mut from = field.editor.unit_at(at, unit);
        if modifiers.contains(KeyModifiers::SHIFT) {
            field.editor.extend_to(at);
            let selected = field.editor.selection().unwrap_or(at..at);
            from = if selected.end == at {
                selected.start..selected.start
            } else {
                selected.end..selected.end
            };
        } else {
            field.editor.select(&from, &from);
        }
        field.reveal = true;
        self.drag = Some(Drag::Field {
            box_id: box_id.to_string(),
            from,
            unit,
        });
        self.dirty = true;
    }

    /// The pointer moved with the button held after a press on a field: selects up to it.
    pub(super) fn drag_field(
        &mut self,
        box_id: &str,
        from: &Range<usize>,
        unit: Unit,
        (x, y): (u16, u16),
    ) {
        let Some(at) = self.field_place(box_id, x, y) else {
            return;
        };
        if let Some(field) = self.field_mut(box_id) {
            let to = field.editor.unit_at(at, unit);
            field.editor.select(from, &to);
            self.dirty = true;
        }
    }

    pub(super) fn clear_field_selection(&mut self) {
        if let Some(box_id) = self.focused_field() {
            if let Some(field) = self.field_mut(&box_id) {
                field.editor.clear_selection();
                self.dirty = true;
            }
        }
    }

    /// Scrolls the focused field, when its cursor moved, as little as it takes to show it.
    pub(super) fn reveal_cursors(&mut self) {
        let Some(box_id) = self.focused_field() else {
            return;
        };
        let Some(body) = self.view_of(&box_id).and_then(|view| view.body) else {
            return;
        };
        let columns = body.area.width().saturating_sub(1);
        let Some(muxbox) = self.ctx.app.get_muxbox_by_id_mut(&box_id) else {
            return;
        };
        let Some(field) = muxbox.field_mut().filter(|field| field.reveal) else {
            return;
        };
        field.reveal = false;
        let (row, _) = field.editor.cursor_cell(&field.editor.rows(columns));
        let height = body.area.height();
        let offset = body.offset_y.clamp((row + 1).saturating_sub(height), row);
        muxbox.vertical_scroll = Some(percent_for_offset(offset, body.max_offset_y()));
    }

    /// Shows the cursor of the focused field after the field changed its size.
    pub(super) fn reveal_after_resize(&mut self) {
        if let Some(box_id) = self.focused_field() {
            if let Some(field) = self.field_mut(&box_id) {
                field.reveal = true;
            }
        }
    }

    /// Sends the text of `box_id`'s field to its script.
    pub(super) fn submit_field(&mut self, box_id: &str) -> Result<(), String> {
        let muxbox = self
            .ctx
            .app
            .get_muxbox_by_id(box_id)
            .ok_or_else(|| format!("there is no box '{}'", box_id))?;
        let field = muxbox.field().ok_or_else(|| no_field(box_id))?;
        if field.sending.is_some() {
            return Err(format!("the text of box '{}' is being sent", box_id));
        }
        if let Some(reason) = &field.unreadable {
            return Err(reason.clone());
        }
        if field.editor.is_blank() {
            return Err("there is nothing to send: the text is blank".to_string());
        }
        let text = field.editor.text().to_string();
        let draft = field.settings.draft.clone();
        let origin = RunOrigin::TextField {
            box_id: box_id.to_string(),
        };
        // One text at a time: the last may still be on its way from a field this one replaced.
        if self.executor.run_for_origin(&origin).is_some() {
            return Err(format!("the last text of box '{}' is being sent", box_id));
        }
        let spec = RunSpec {
            origin: origin.clone(),
            target_box: box_id.to_string(),
            script: field.settings.script.clone().unwrap_or_default(),
            mode: ExecutionMode::Immediate,
            terminal_size: None,
            environment: Vec::new(),
            input: Some(text.clone()),
        };
        let run = self.executor.start(spec, origin.stream_id(box_id))?;
        self.sent.insert(run, draft);
        if let Some(field) = self.field_mut(box_id) {
            field.sending = Some(run);
            field.editor.clear_selection();
        }
        self.publish(Notification::TextSubmitted {
            box_id: box_id.to_string(),
            text,
        });
        self.dirty = true;
        Ok(())
    }

    /// The script a text was sent to ended. When it took the text, the field is empty again and
    /// the draft gone; otherwise the text stays, and a notice says why.
    pub(super) fn finish_sending(
        &mut self,
        run: RunId,
        box_id: &str,
        status: &StreamStatus,
        output: Option<String>,
    ) {
        let draft = self.sent.remove(&run).flatten();
        let took = *status == StreamStatus::Exited(0);
        let ours = match self.field_mut(box_id) {
            Some(field) if field.sending == Some(run) => {
                field.sending = None;
                if took {
                    field.editor.set_text("");
                    field.unsaved = false;
                    field.reveal = true;
                }
                true
            }
            _ => false,
        };
        self.dirty = true;
        if took {
            // Another field shown there since may have the same draft open: it is that field's.
            let reopened = !ours
                && self
                    .field_mut(box_id)
                    .is_some_and(|field| field.settings.draft == draft && field.unsaved);
            if let Some(draft) = draft.filter(|_| !reopened) {
                if let Err(e) = remove_if_there(&self.draft_path(&draft)) {
                    self.notify(format!("cannot remove the draft '{}': {}", draft, e), true);
                }
            }
            return;
        }
        let said = output.map(|output| crate::text::sanitize_output(&output));
        let reason = said
            .iter()
            .flatten()
            .map(|line| crate::utils::strip_ansi_codes(line).trim().to_string())
            .rfind(|line| !line.is_empty())
            .unwrap_or_else(|| super::runs::describe_end(status));
        self.notify(format!("not sent: {}", reason), true);
    }

    fn draft_path(&self, draft: &str) -> PathBuf {
        self.base_dir.join(draft)
    }

    /// Reads the draft of every field that has not been read, and shows its text.
    pub(super) fn load_drafts(&mut self) {
        let base_dir = self.base_dir.clone();
        let mut problems = Vec::new();
        for muxbox in field_boxes_mut(&mut self.ctx.app) {
            let id = muxbox.id.clone();
            let Some(stream) = muxbox.streams.values_mut().find(|s| s.field.is_some()) else {
                continue;
            };
            let Some(field) = stream.field.as_deref_mut().filter(|field| !field.loaded) else {
                continue;
            };
            field.loaded = true;
            field.reveal = true;
            let Some(draft) = &field.settings.draft else {
                continue;
            };
            match fs::read_to_string(base_dir.join(draft)) {
                Ok(text) => field.editor = crate::text_field::Editor::new(&text),
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => {
                    let why = format!("cannot read the draft '{}': {}", draft, e);
                    field.unreadable = Some(why.clone());
                    stream.status = StreamStatus::Failed(why.clone());
                    problems.push(format!("box '{}': {}", id, why));
                }
            }
        }
        for problem in problems {
            self.notify(problem, true);
        }
    }

    /// Writes the draft of every field whose text changed since its draft was written.
    pub(super) fn save_drafts(&mut self) {
        let base_dir = self.base_dir.clone();
        let mut problems = Vec::new();
        for muxbox in field_boxes_mut(&mut self.ctx.app) {
            let Some(field) = muxbox.field_mut().filter(|field| field.unsaved) else {
                continue;
            };
            // One that cannot be written is tried again at the next change.
            field.unsaved = false;
            let Some(draft) = &field.settings.draft else {
                continue;
            };
            let path = base_dir.join(draft);
            let written = if field.editor.text().is_empty() {
                remove_if_there(&path)
            } else {
                write_draft(&path, field.editor.text())
            };
            if let Err(e) = written {
                problems.push(format!("cannot keep the draft '{}': {}", draft, e));
            }
        }
        for problem in problems {
            self.notify(problem, true);
        }
    }

    /// The text of `box_id`'s field and whether it is being sent.
    pub(super) fn field_state(&self, box_id: &str) -> Result<serde_json::Value, String> {
        let muxbox = self.ctx.app.get_muxbox_by_id(box_id);
        let muxbox = muxbox.ok_or_else(|| format!("there is no box '{}'", box_id))?;
        let field = muxbox.field().ok_or_else(|| no_field(box_id))?;
        Ok(serde_json::json!({
            "text": field.editor.text(),
            "sending": field.sending.is_some(),
        }))
    }

    pub(super) fn set_field_text(&mut self, box_id: &str, text: &str) -> Result<(), String> {
        let muxbox = self.ctx.app.get_muxbox_by_id_mut(box_id);
        let muxbox = muxbox.ok_or_else(|| format!("there is no box '{}'", box_id))?;
        let field = muxbox.field_mut().ok_or_else(|| no_field(box_id))?;
        if let Some(reason) = &field.unreadable {
            return Err(reason.clone());
        }
        if field.sending.is_some() {
            return Err(format!("the text of box '{}' is being sent", box_id));
        }
        self.edit_field(box_id, |field| {
            field.editor.set_text(text);
            true
        });
        Ok(())
    }

    /// Where the cursor of what has the keys is on screen: the focused field's, or the focused
    /// terminal's. The terminal BoxMux runs in composes input there.
    pub(super) fn input_cursor(
        &self,
        views: &[crate::render::box_view::BoxView],
    ) -> Option<(u16, u16)> {
        let box_id = self.focused_box_id()?;
        let view = views.iter().find(|view| view.id == box_id)?;
        let (x, y) = match view.caret {
            Some(caret) => caret,
            None => {
                let body = view.body.as_ref()?;
                let run = self.terminal_run_of(&box_id)?;
                let session = self.executor.get(run)?.pty()?;
                let (column, row) = session.emulator().lock().cursor_in_lines();
                let row = row.checked_sub(body.offset_y)?;
                let (x, y) = (body.area.left() + column, body.area.top() + row);
                body.area.contains_point(x, y).then_some((x, y))?
            }
        };
        Some((u16::try_from(x).ok()?, u16::try_from(y).ok()?))
    }

    /// Carries the field of `previous` into the box that replaces it, when that has a field with
    /// the same draft: its text, cursor and undo, and whether it is being sent.
    pub(super) fn keep_field(previous: &MuxBox, replacement: &mut MuxBox) {
        let (Some(was), Some(is)) = (previous.field(), replacement.field_mut()) else {
            return;
        };
        if was.settings.draft == is.settings.draft {
            let settings = std::mem::take(&mut is.settings);
            *is = Field {
                settings,
                ..was.clone()
            };
        }
    }
}

fn no_field(box_id: &str) -> String {
    format!("box '{}' has no text_field", box_id)
}

/// Every box with a text field, in every layout of `app`.
fn field_boxes_mut(app: &mut crate::App) -> Vec<&mut MuxBox> {
    fn visit<'a>(muxboxes: &'a mut [MuxBox], out: &mut Vec<&'a mut MuxBox>) {
        for muxbox in muxboxes {
            if muxbox.text_field.is_some() {
                out.push(muxbox);
            } else {
                visit(muxbox.children.as_deref_mut().unwrap_or_default(), out);
            }
        }
    }
    let mut out = Vec::new();
    for layout in &mut app.layouts {
        visit(layout.children.as_deref_mut().unwrap_or_default(), &mut out);
    }
    out
}

fn remove_if_there(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// Writes `text` to `path` whole or not at all: to a file beside it, readable by its owner
/// alone, which then takes its place.
fn write_draft(path: &Path, text: &str) -> io::Result<()> {
    let folder = path
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty());
    if let Some(folder) = folder {
        fs::create_dir_all(folder)?;
    }
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{}.tmp", std::process::id()));
    let beside = path.with_file_name(name);
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let written = options
        .open(&beside)
        .and_then(|mut file| file.write_all(text.as_bytes()))
        .and_then(|_| fs::rename(&beside, path));
    if written.is_err() {
        let _ = fs::remove_file(&beside);
    }
    written
}
