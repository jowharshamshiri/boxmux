//! A screen of cells, with its scrollback.

use super::*;
use std::collections::VecDeque;

/// Whether a screen with room left shows lines of its scrollback again. On Windows it does not:
/// the console host keeps a screen of its own, with no scrollback, adds empty rows at the bottom
/// of it as it grows, and places the cursor by that screen.
pub(super) const ROOM_SHOWS_SCROLLBACK: bool = cfg!(not(windows));

#[derive(Debug, Clone)]
pub struct TerminalScreenBuffer {
    pub content: Vec<TerminalRow>,
    /// Rows that scrolled off the top of the screen, oldest first, without the blank cells after
    /// their text.
    pub scrollback: VecDeque<TerminalRow>,
    /// Where the first row kept is in the terminal's text.
    pub first: RowOrigin,
    pub cursor: CursorState,
    pub max_scrollback: usize,
    pub width: usize,
    pub height: usize,
}

impl TerminalScreenBuffer {
    pub fn new(width: usize, height: usize, max_scrollback: usize) -> Self {
        TerminalScreenBuffer {
            content: vec![TerminalRow::filled(&TerminalCell::default(), width); height],
            scrollback: VecDeque::new(),
            first: RowOrigin::default(),
            cursor: CursorState {
                x: 0,
                y: 0,
                visible: true,
            },
            max_scrollback,
            width,
            height,
        }
    }

    /// Keeps `row`, which scrolled off the top, in the scrollback. A full scrollback lets go of
    /// its oldest row for it. One that laying its lines out in more rows left over the limit
    /// keeps them until then, so no text is lost by narrowing the screen.
    pub fn push_scrollback(&mut self, mut row: TerminalRow) {
        if self.max_scrollback == 0 {
            return;
        }
        if self.scrollback.len() >= self.max_scrollback {
            if let Some(gone) = self.scrollback.pop_front() {
                self.first = self.first.after(&gone);
            }
        }
        row.trim();
        self.scrollback.push_back(row);
    }

    /// Lets go of the scrollback.
    pub fn clear_scrollback(&mut self) {
        for gone in self.scrollback.drain(..) {
            self.first = self.first.after(&gone);
        }
    }

    /// Blanks every cell and puts the cursor at the top left.
    pub fn clear_screen(&mut self) {
        for row in &mut self.content {
            row.fill(TerminalCell::default());
            row.end_line();
        }
        self.cursor.x = 0;
        self.cursor.y = 0;
    }

    /// Makes the screen `new_width` by `new_height` cells, keeping the cells that are on both:
    /// what the alternate screen does, whose program draws it again at its new size.
    pub fn crop(&mut self, new_width: usize, new_height: usize) {
        self.width = new_width;
        self.height = new_height;
        for row in &mut self.content {
            row.resize(new_width);
            row.end_line();
            // A wide character cut in half at the new edge cannot be shown.
            if let Some(last) = row.last_mut() {
                if last.glyph.width() == 2 {
                    last.glyph = Glyph::SPACE;
                }
            }
        }
        // A shorter screen keeps the rows around the cursor, which is at the bottom of what a
        // program has drawn.
        while self.content.len() > new_height && self.cursor.y > 0 {
            self.content.remove(0);
            self.cursor.y -= 1;
        }
        self.content.truncate(new_height);
        self.fill_up();
        self.cursor.x = self.cursor.x.min(new_width - 1);
        self.cursor.y = self.cursor.y.min(new_height - 1);
    }

    /// Makes the screen `new_width` by `new_height` cells and lays its lines, and those of the
    /// scrollback, out again at the new width, so that no text is cut and each line is as long as
    /// the screen lets it be. The cursor stays on its character, and so does each of `places`, as
    /// rows of the screen. `past` says that the cursor is past the last column, where the next
    /// character wraps; whether it is now is returned.
    ///
    /// The screen then shows the end of the text, as much of it as fits, with the cursor in it.
    /// A screen with room left shows lines of the scrollback again, but none from before the
    /// program last erased the whole screen.
    pub fn reflow(
        &mut self,
        new_width: usize,
        new_height: usize,
        past: bool,
        places: &mut [Place],
    ) -> bool {
        let history = self.scrollback.len();
        let place = |column, row, past| Place {
            row: history + row,
            column,
            past,
        };
        let mut kept = vec![
            place(self.cursor.x, self.cursor.y, past),
            // Where the screen began.
            place(0, 0, false),
        ];
        kept.extend(places.iter().map(|p| place(p.column, p.row, p.past)));
        // The rows under the last one written in and the cursor are only room.
        let written = self.content.iter().rposition(|row| row.used() > 0);
        let used = written.map_or(0, |last| last + 1).max(self.cursor.y + 1);
        self.content.truncate(used);
        for place in &mut kept {
            place.row = place.row.min(history + used - 1);
        }
        let rows = self.scrollback.drain(..).chain(self.content.drain(..));
        let mut rows = row::reflow(rows, new_width, &mut kept);

        let page = rows.iter().rposition(TerminalRow::ends_page);
        let first = if ROOM_SHOWS_SCROLLBACK {
            page.map_or(0, |last| last + 1)
        } else {
            kept[1].row
        };
        let top = first
            .max(rows.len().saturating_sub(new_height))
            .min(kept[0].row);
        self.content = rows.split_off(top);
        self.content.truncate(new_height);
        for row in &mut self.content {
            row.resize(new_width);
        }
        self.scrollback = rows.into();
        self.width = new_width;
        self.height = new_height;
        self.fill_up();
        self.cursor.x = kept[0].column;
        self.cursor.y = kept[0].row - top;
        for (place, now) in places.iter_mut().zip(&kept[2..]) {
            *place = Place {
                row: now.row.saturating_sub(top).min(new_height - 1),
                ..*now
            };
        }
        kept[0].past
    }

    /// Adds blank rows at the bottom until the screen is as tall as it should be.
    fn fill_up(&mut self) {
        let blank = TerminalRow::filled(&TerminalCell::default(), self.width);
        self.content.resize(self.height, blank);
    }

    /// Ends the line above row `y` of the screen where it is: row `y` no longer goes on with it.
    pub fn part_above(&mut self, y: usize) {
        let above = match y.checked_sub(1) {
            Some(above) => self.content.get_mut(above),
            None => self.scrollback.back_mut(),
        };
        if let Some(row) = above {
            row.end_line();
        }
    }

    /// Notes that the program erased the whole screen: what it draws now is no part of what
    /// scrolled off before.
    pub fn start_page(&mut self) {
        if let Some(row) = self.scrollback.back_mut() {
            row.end_page();
        }
    }

    /// The lines with SGR sequences for their colors: the scrollback (when
    /// `include_scrollback`) and the screen. When `cursor` is set, the cell under the cursor is
    /// shown in reverse video.
    pub fn to_content_lines(&self, include_scrollback: bool, cursor: bool) -> Vec<String> {
        let mut lines = Vec::new();
        if include_scrollback {
            lines.extend(self.scrollback.iter().map(|row| row_to_string(row, None)));
        }
        for (y, row) in self.content.iter().enumerate() {
            let cursor_x = (cursor && y == self.cursor.y).then_some(self.cursor.x);
            lines.push(row_to_string(row, cursor_x));
        }
        lines
    }
}

/// A row as text with SGR sequences for its colors and attributes and OSC 8 sequences around
/// the cells of each hyperlink, the cell at `cursor_x` in reverse video. The right halves of
/// wide characters are left out.
fn row_to_string(row: &[TerminalCell], cursor_x: Option<usize>) -> String {
    fn sgr(cell: &TerminalCell) -> String {
        let mut codes = vec!["0".to_string()];
        for (on, code) in [
            (cell.bold, "1"),
            (cell.dim, "2"),
            (cell.italic, "3"),
            (cell.underline, "4"),
            (cell.blink, "5"),
            (cell.reverse, "7"),
            (cell.hidden, "8"),
            (cell.strikethrough, "9"),
        ] {
            if on {
                codes.push(code.to_string());
            }
        }
        if let Some(fg) = cell.fg_color {
            codes.push(fg.sgr(false));
        }
        if let Some(bg) = cell.bg_color {
            codes.push(bg.sgr(true));
        }
        format!("\x1b[{}m", codes.join(";"))
    }
    // The cursor on the right half of a wide character is shown on its left half.
    let cursor_x = cursor_x.map(|x| {
        if x > 0 && row.get(x).is_some_and(|c| c.glyph == WIDE_CONTINUATION) {
            x - 1
        } else {
            x
        }
    });
    let plain = sgr(&TerminalCell::default());
    let mut result = String::new();
    let mut current = plain.clone();
    let mut link: Option<&Arc<Link>> = None;
    for (x, cell) in row.iter().enumerate() {
        if cell.glyph == WIDE_CONTINUATION {
            continue;
        }
        if link != cell.link.as_ref() {
            if link.is_some() {
                result.push_str(crate::link::CLOSE);
            }
            if let Some(opened) = &cell.link {
                result.push_str(&opened.open_sequence());
            }
            link = cell.link.as_ref();
        }
        let wanted = if cursor_x == Some(x) {
            let mut shown = cell.clone();
            shown.reverse = !shown.reverse;
            sgr(&shown)
        } else {
            sgr(cell)
        };
        if wanted != current {
            result.push_str(&wanted);
            current = wanted;
        }
        cell.glyph.push_to(&mut result);
    }
    if link.is_some() {
        result.push_str(crate::link::CLOSE);
    }
    if current != plain {
        result.push_str("\x1b[0m");
    }
    result
}
