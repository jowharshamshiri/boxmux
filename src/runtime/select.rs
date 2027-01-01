//! Selecting text with the mouse, and copying it.
//!
//! A press on text or on a menu entry is a click until the pointer moves: a drag then selects,
//! and what the press would have done is left undone. The release copies what is selected.

use super::runs::what_was_copied;
use super::{Drag, Runtime};
use crate::render::box_view::{percent_for_offset, BoxHit, BoxView};
use crate::render::selection::{joined, Span, Spot};
use crate::runtime::display::Display;
use crossterm::event::{KeyModifiers, MouseEvent};
use std::time::{Duration, Instant};

/// Presses on the same cell within this of the one before count as a double or triple click.
const CLICK_AGAIN: Duration = Duration::from_millis(400);
/// How often a box scrolls while a drag is held past its edge.
pub(super) const SCROLL_EVERY: Duration = Duration::from_millis(50);
/// The most lines or columns it scrolls each time, however far past the edge the pointer is.
const SCROLL_MOST: usize = 10;

/// The selected text of one box.
#[derive(Debug, Clone)]
pub(super) struct Selection {
    pub box_id: String,
    stream_id: String,
    /// The character, word or line the selection began at, which it always holds.
    from: Span,
    unit: Unit,
    span: Span,
    /// What is selected. When the text there is no longer this, the selection ends.
    text: String,
    /// Where the box's reader is, as last drawn.
    reading: Option<Reading>,
    /// The box was at its bottom when the selection began: it goes back there when it ends.
    follows: bool,
}

/// The text at the top of a box, how many rows its content had, and how far it was scrolled.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Reading {
    top: Spot,
    rows: usize,
    scroll: f64,
}

/// What a selection grows by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Unit {
    Character,
    Word,
    Line,
}

/// A press that is a click unless the pointer moves.
#[derive(Debug, Clone)]
pub(super) struct Press {
    pub box_id: String,
    pub at: (u16, u16),
    /// The character pressed, or the nearest to it.
    pub near: Option<Span>,
    /// The menu entry pressed.
    pub choice: Option<usize>,
    /// The press as the program in the terminal gets it if it is a click: a press with Alt held,
    /// whose drag selects over a program that takes the mouse.
    pub held: Option<(MouseEvent, usize, usize)>,
}

/// The last press on text, to tell a double or triple click.
#[derive(Debug, Clone)]
pub(super) struct LastPress {
    at: (u16, u16),
    when: Instant,
    count: u8,
}

fn grown(view: &BoxView, at: &Span, unit: Unit) -> Option<Span> {
    let body = view.body.as_ref()?;
    Some(match unit {
        Unit::Character => at.clone(),
        Unit::Word => body.word_at(at),
        Unit::Line => body.line_at(at),
    })
}

impl<D: Display> Runtime<D> {
    /// A left press on the text of `box_id`: ends the selection, or extends it with Shift held,
    /// and begins one of a word or a line when it is the second or the third on its cell.
    pub(super) fn press_text(&mut self, box_id: &str, x: u16, y: u16, modifiers: KeyModifiers) {
        let extends = modifiers.contains(KeyModifiers::SHIFT)
            && self.selection.as_ref().is_some_and(|s| s.box_id == box_id);
        if extends {
            self.last_press = None;
            self.drag = Some(Drag::Select {
                box_id: box_id.to_string(),
            });
            self.extend_selection(x, y);
            return;
        }
        let count = self.count_press(x, y);
        // Read before the selection ends, which may take the box back to its bottom.
        let near = self.span_near(box_id, x, y);
        let unit = match count {
            1 => {
                self.clear_selection();
                self.drag = Some(Drag::Press(Press {
                    box_id: box_id.to_string(),
                    at: (x, y),
                    near,
                    choice: None,
                    held: None,
                }));
                return;
            }
            2 => Unit::Word,
            _ => Unit::Line,
        };
        self.begin_selection(box_id, near, unit);
    }

    /// Counts a press on text at (`x`, `y`): 1, or 2 or 3 for the second or third of a double or
    /// triple click.
    pub(super) fn count_press(&mut self, x: u16, y: u16) -> u8 {
        let now = Instant::now();
        let count = match &self.last_press {
            Some(last) if last.at == (x, y) && now - last.when <= CLICK_AGAIN => last.count % 3 + 1,
            _ => 1,
        };
        self.last_press = Some(LastPress {
            at: (x, y),
            when: now,
            count,
        });
        count
    }

    /// The character of the text of `box_id` at (`x`, `y`), or the nearest to it.
    pub(super) fn span_near(&mut self, box_id: &str, x: u16, y: u16) -> Option<Span> {
        let body = self.view_of(box_id)?.body?;
        body.span_near(usize::from(x), usize::from(y))
    }

    /// Begins a selection in `box_id` at `near`, and the drag that extends it.
    fn begin_selection(&mut self, box_id: &str, near: Option<Span>, unit: Unit) {
        let Some(view) = self.view_of(box_id) else {
            return;
        };
        let Some(muxbox) = self.ctx.app.get_muxbox_by_id(box_id) else {
            return;
        };
        let (Some(stream), Some(body), Some(near)) =
            (muxbox.get_selected_stream(), view.body.as_ref(), near)
        else {
            return;
        };
        let scroll = muxbox.current_vertical_scroll();
        let reading = body.reading();
        let from = grown(&view, &near, unit).expect("the view has a body");
        self.selection = Some(Selection {
            box_id: box_id.to_string(),
            stream_id: stream.id.clone(),
            text: body.text_of(&from),
            span: from.clone(),
            from,
            unit,
            reading: reading.map(|(top, rows)| Reading { top, rows, scroll }),
            follows: body.max_offset_y() > 0 && body.offset_y == body.max_offset_y(),
        });
        self.drag = Some(Drag::Select {
            box_id: box_id.to_string(),
        });
        self.dirty = true;
    }

    /// The pointer moved with the button held after `press`: a drag, unless it is only a slip
    /// along the menu entry pressed.
    pub(super) fn move_press(&mut self, press: Press, x: u16, y: u16) {
        let slipped = press.choice.is_some() && y == press.at.1 && x.abs_diff(press.at.0) <= 1;
        if (x, y) == press.at || slipped {
            return;
        }
        self.last_press = None;
        self.drag = None;
        self.selection = None;
        self.begin_selection(&press.box_id, press.near, Unit::Character);
        self.extend_selection(x, y);
    }

    /// The button came up where it was pressed: the click does what it does.
    pub(super) fn release_press(&mut self, press: Press, release: &MouseEvent) {
        if let Some(index) = press.choice {
            let on_entry = self.view_of(&press.box_id).is_some_and(|view| {
                let (x, y) = (usize::from(press.at.0), usize::from(press.at.1));
                view.hit(x, y) == Some(BoxHit::Choice(index))
            });
            let choice = super::input::muxbox_choice_id(&self.ctx.app, &press.box_id, index);
            if let Some(choice_id) = choice.filter(|_| on_entry) {
                self.activate_choice(&press.box_id, &choice_id);
            }
        }
        if let Some((pressed, column, row)) = press.held {
            if let Some(run) = self.terminal_run_of(&press.box_id) {
                self.forward_mouse(run, column, row, &pressed);
                self.forward_mouse(run, column, row, release);
            }
        }
    }

    /// Extends the selection to what is at (`x`, `y`), or nearest to it.
    pub(super) fn extend_selection(&mut self, x: u16, y: u16) {
        let Some(selection) = self.selection.clone() else {
            return;
        };
        let Some(view) = self.view_of(&selection.box_id) else {
            return;
        };
        let near = view
            .body
            .as_ref()
            .and_then(|body| body.span_near(usize::from(x), usize::from(y)));
        let Some(to) = near.and_then(|near| grown(&view, &near, selection.unit)) else {
            return;
        };
        let span = joined(&selection.from, &to);
        if let Some(selection) = self.selection.as_mut().filter(|s| s.span != span) {
            selection.span = span;
            self.dirty = true;
        }
        self.scroll_when_past_edge();
    }

    /// Sees to it that the box goes on scrolling while a drag that selects is past its edge.
    pub(super) fn scroll_when_past_edge(&mut self) {
        self.scroll_due = self.scroll_past_edge().and(
            self.scroll_due
                .or_else(|| Some(Instant::now() + SCROLL_EVERY)),
        );
    }

    /// How far, in lines and columns, a box whose text is being selected scrolls for a pointer
    /// past its edge. `None` when the pointer is not, or the box is at its end already.
    fn scroll_past_edge(&mut self) -> Option<(isize, isize)> {
        let (Drag::Select { box_id } | Drag::Field { box_id, .. }) = self.drag.as_ref()? else {
            return None;
        };
        let box_id = box_id.clone();
        let (x, y) = self.pointer?;
        let body = self.view_of(&box_id)?.body?;
        let past = |at: u16, low: usize, high: usize, offset: usize, most: usize| -> isize {
            let at = usize::from(at);
            let (before, after) = (low.saturating_sub(at), at.saturating_sub(high));
            let step = |cells: usize| cells.div_ceil(2).min(SCROLL_MOST);
            step(after).min(most - offset) as isize - step(before).min(offset) as isize
        };
        let area = body.area;
        let lines = past(
            y,
            area.top(),
            area.bottom(),
            body.offset_y,
            body.max_offset_y(),
        );
        let columns = if self.view_of(&box_id)?.horizontal_scrollbar.is_some() {
            past(
                x,
                area.left(),
                area.right(),
                body.offset_x,
                body.max_offset_x(),
            )
        } else {
            0
        };
        (lines != 0 || columns != 0).then_some((lines, columns))
    }

    /// Scrolls the box whose text is being selected when that is due, and selects on.
    pub(super) fn scroll_selection(&mut self, now: Instant) {
        if self.scroll_due.is_none_or(|due| now < due) {
            return;
        }
        self.scroll_due = None;
        let (Some((lines, columns)), Some((x, y))) = (self.scroll_past_edge(), self.pointer) else {
            return;
        };
        match self.drag.clone() {
            Some(Drag::Select { box_id }) => {
                self.scroll_box(&box_id, lines, columns);
                self.extend_selection(x, y);
            }
            Some(Drag::Field { box_id, from, unit }) => {
                self.scroll_box(&box_id, lines, columns);
                self.drag_field(&box_id, &from, unit, (x, y));
                self.scroll_when_past_edge();
            }
            _ => {}
        }
    }

    /// The drag ended: what it selected is copied.
    pub(super) fn finish_selection(&mut self) {
        self.scroll_due = None;
        let Some(selection) = self.selection.clone() else {
            return;
        };
        let text = self
            .view_of(&selection.box_id)
            .and_then(|view| view.body)
            .map(|body| body.text_of(&selection.span))
            .unwrap_or_default();
        if text.is_empty() {
            self.clear_selection();
            return;
        }
        if let Some(selection) = &mut self.selection {
            selection.text = text.clone();
        }
        self.copy_text(&text);
    }

    pub(super) fn clear_selection(&mut self) {
        self.scroll_due = None;
        let Some(selection) = self.selection.take() else {
            return;
        };
        self.dirty = true;
        let Some(muxbox) = self.ctx.app.get_muxbox_by_id_mut(&selection.box_id) else {
            return;
        };
        let scroll = muxbox.current_vertical_scroll();
        // One who scrolled meanwhile reads where they scrolled to.
        if selection.follows && selection.reading.is_some_and(|r| r.scroll == scroll) {
            muxbox.vertical_scroll = Some(100.0);
        }
    }

    /// Keeps the box whose text is selected showing the same text at its top as its content
    /// grows, and notes where its reader is now.
    pub(super) fn keep_selection_still(&mut self) {
        let Some(selection) = self.selection.clone() else {
            return;
        };
        let Some(body) = self.view_of(&selection.box_id).and_then(|view| view.body) else {
            return;
        };
        let Some(muxbox) = self.ctx.app.get_muxbox_by_id_mut(&selection.box_id) else {
            return;
        };
        let (Some((mut top, rows)), mut scroll) =
            (body.reading(), muxbox.current_vertical_scroll())
        else {
            return;
        };
        if let Some(last) = selection.reading {
            if last.scroll == scroll && last.rows != rows {
                top = last.top;
                scroll = percent_for_offset(body.offset_showing(top), body.max_offset_y());
                muxbox.vertical_scroll = Some(scroll);
            }
        }
        if let Some(selection) = &mut self.selection {
            selection.reading = Some(Reading { top, rows, scroll });
        }
    }

    /// The selected text of `box_id`, if some of it is.
    pub(super) fn selected_text(&self, box_id: &str) -> Option<String> {
        let selection = self.selection.as_ref().filter(|s| s.box_id == box_id)?;
        Some(selection.text.clone())
    }

    /// Whether `box_id` holds still for its reader, who is selecting or has selected text in it:
    /// its output does not take it to the bottom then.
    pub(super) fn holds_still(&self, box_id: &str) -> bool {
        self.selection.as_ref().is_some_and(|s| s.box_id == box_id)
    }

    /// Marks what is selected in `views`, and ends the selection when its box no longer shows
    /// that text. While the button is held the selection is of places, whatever they show.
    pub(super) fn mark_selection(&mut self, views: &mut [BoxView]) {
        let Some(selection) = &self.selection else {
            return;
        };
        let held = matches!(self.drag, Some(Drag::Select { .. }));
        let shows = self
            .ctx
            .app
            .get_muxbox_by_id(&selection.box_id)
            .and_then(|muxbox| muxbox.get_selected_stream())
            .is_some_and(|stream| stream.id == selection.stream_id);
        let view = views.iter_mut().find(|view| view.id == selection.box_id);
        let kept = view.filter(|view| {
            let body = view.body.as_ref();
            shows && body.is_some_and(|b| held || b.text_of(&selection.span) == selection.text)
        });
        match kept {
            Some(view) => view.selection = Some(selection.span.clone()),
            None => {
                self.clear_selection();
                if held {
                    self.drag = None;
                }
            }
        }
    }

    /// Puts `text` on the clipboard and says what was copied, or why it was not.
    pub(super) fn copy_text(&mut self, text: &str) {
        match self.display.copy_to_clipboard(text) {
            Ok(()) => self.notify(format!("copied {}", what_was_copied(text)), false),
            Err(e) => self.notify(format!("cannot copy to the clipboard: {}", e), true),
        }
    }
}
