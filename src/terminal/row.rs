//! A row of the terminal's cells, which knows whether its line goes on in the row under it.

use super::*;
use std::ops::{Deref, DerefMut};

/// A row of cells. A line longer than the screen is wide is kept in several rows, each but the
/// last of which says that the line goes on ([`TerminalRow::wraps_at`]), so the line can be laid
/// out again when the width changes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TerminalRow {
    cells: Vec<TerminalCell>,
    wraps_at: Option<usize>,
    ends_page: bool,
}

impl TerminalRow {
    /// A row of `width` cells like `blank`, a line of its own.
    pub fn filled(blank: &TerminalCell, width: usize) -> Self {
        TerminalRow::of(vec![blank.clone(); width])
    }

    /// A row holding `cells`, a line of its own.
    pub fn of(cells: Vec<TerminalCell>) -> Self {
        TerminalRow {
            cells,
            wraps_at: None,
            ends_page: false,
        }
    }

    /// How many of the row's cells its line fills before it goes on in the next row, or `None`
    /// when the line ends in this row. It is one fewer than the row has when a two-column
    /// cluster did not fit in the last one.
    pub fn wraps_at(&self) -> Option<usize> {
        self.wraps_at
    }

    /// Notes that the line, which fills `cells` cells here, goes on in the next row.
    pub fn wrap_at(&mut self, cells: usize) {
        self.wraps_at = Some(cells);
    }

    /// Ends the line in this row: what follows it is a line of its own.
    pub fn end_line(&mut self) {
        self.wraps_at = None;
    }

    /// Whether the program erased the whole screen under this row: what it drew after is a page
    /// of its own, which a taller screen does not show this row above.
    pub fn ends_page(&self) -> bool {
        self.ends_page
    }

    /// Notes that the program erased the whole screen under this row.
    pub fn end_page(&mut self) {
        self.ends_page = true;
        self.wraps_at = None;
    }

    /// Columns up to the last cell something was written in or that has a color.
    pub fn used(&self) -> usize {
        let blank = TerminalCell::default();
        self.cells
            .iter()
            .rposition(|c| *c != blank)
            .map_or(0, |last| last + 1)
    }

    /// Columns up to the last cell that shows text, a link or an attribute: what follows is
    /// blanks, whose background alone may differ.
    fn text_end(&self) -> usize {
        self.cells
            .iter()
            .rposition(|cell| {
                *cell
                    != TerminalCell {
                        bg_color: cell.bg_color,
                        ..TerminalCell::default()
                    }
            })
            .map_or(0, |last| last + 1)
    }

    /// Lets go of the blank cells after the row's text, which a row that left the screen has no
    /// use for.
    pub fn trim(&mut self) {
        let used = self.used();
        self.cells.truncate(used);
        self.cells.shrink_to_fit();
    }

    /// Makes the row `width` cells, blank ones added or the last ones let go of.
    pub fn resize(&mut self, width: usize) {
        self.cells.resize(width, TerminalCell::default());
    }
}

impl Deref for TerminalRow {
    type Target = Vec<TerminalCell>;

    fn deref(&self) -> &Vec<TerminalCell> {
        &self.cells
    }
}

impl DerefMut for TerminalRow {
    fn deref_mut(&mut self) -> &mut Vec<TerminalCell> {
        &mut self.cells
    }
}

/// Where a row is in the terminal's text: the number of its line, counted from the terminal's
/// first, and how many of the line's cells come before it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct RowOrigin {
    pub line: usize,
    pub offset: usize,
}

impl RowOrigin {
    /// Where the row after `row`, which is here, is.
    pub fn after(self, row: &TerminalRow) -> RowOrigin {
        match row.wraps_at() {
            Some(cells) => RowOrigin {
                offset: self.offset + cells,
                ..self
            },
            None => RowOrigin {
                line: self.line + 1,
                offset: 0,
            },
        }
    }
}

/// A place among rows, such as the cursor's, that stays on its character as they are laid out
/// again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    pub row: usize,
    pub column: usize,
    /// Past the character at `column`, the last one of its row: the next character printed here
    /// goes to the next row.
    pub past: bool,
}

/// Lays `rows` out again for a screen `width` cells wide: each line, the rows that go on in the
/// next joined, is wrapped at the new width. Each of `places` is moved to where its character
/// went. Blank cells after the end of a line are left out, but for those before a place in them.
pub fn reflow(
    rows: impl IntoIterator<Item = TerminalRow>,
    width: usize,
    places: &mut [Place],
) -> Vec<TerminalRow> {
    // Where each place was: `places` says where it is as soon as its line is laid out.
    let was = places.to_vec();
    let mut out = Vec::new();
    // The line being joined, and each place in it with its offset there.
    let mut line: Vec<TerminalCell> = Vec::new();
    let mut inside: Vec<(usize, usize)> = Vec::new();
    for (index, mut row) in rows.into_iter().enumerate() {
        let before = line.len();
        let mut reached = 0;
        for (which, place) in was.iter().enumerate().filter(|(_, p)| p.row == index) {
            let column = place.column + usize::from(place.past);
            let column = row.wraps_at.map_or(column, |at| column.min(at));
            reached = reached.max(column);
            inside.push((which, before + column));
        }
        if let Some(at) = row.wraps_at {
            row.cells.resize(at, TerminalCell::default());
            line.append(&mut row.cells);
            continue;
        }
        let needed = before + row.text_end().max(reached);
        row.cells
            .resize(row.used().max(reached), TerminalCell::default());
        let first = out.len();
        // Most lines are one row before and after: its cells stay where they are.
        if before == 0 && row.cells.len() <= width {
            out.push(TerminalRow::of(row.cells));
            settle(places, &mut inside, &[0], first, width);
        } else {
            line.append(&mut row.cells);
            let starts = lay_out(std::mem::take(&mut line), needed, width, &mut out);
            settle(places, &mut inside, &starts, first, width);
        }
        if row.ends_page {
            out.last_mut()
                .expect("a line takes a row at least")
                .end_page();
        }
    }
    out
}

/// Wraps `line` into rows of at most `width` cells, added to `out`, and returns the offset in
/// the line each begins at. The cells after the first `needed` are blanks with a background:
/// they fill the last row and no other.
fn lay_out(
    line: Vec<TerminalCell>,
    needed: usize,
    width: usize,
    out: &mut Vec<TerminalRow>,
) -> Vec<usize> {
    let mut starts = vec![0];
    let mut row: Vec<TerminalCell> = Vec::new();
    let mut offset = 0;
    let mut cells = line.into_iter().peekable();
    while let Some(mut cell) = cells.next() {
        let wide = cells.next_if(|next| next.glyph == WIDE_CONTINUATION);
        let columns = 1 + usize::from(wide.is_some());
        if row.len() + columns > width && !row.is_empty() {
            if offset >= needed {
                break;
            }
            let at = row.len();
            let mut full = TerminalRow::of(std::mem::take(&mut row));
            full.wrap_at(at);
            full.resize(width);
            out.push(full);
            starts.push(offset);
        }
        offset += columns;
        if columns > width {
            // A screen one column wide has no room for a two-column character.
            cell.glyph = Glyph::SPACE;
            row.push(cell);
        } else {
            row.push(cell);
            row.extend(wide);
        }
    }
    out.push(TerminalRow::of(row));
    starts
}

/// Moves each place of `inside`, given by its offset in a line, to the row and column it is at
/// now: the line's rows begin at the offsets `starts`, and the first is row `first`.
fn settle(
    places: &mut [Place],
    inside: &mut Vec<(usize, usize)>,
    starts: &[usize],
    first: usize,
    width: usize,
) {
    for (which, offset) in inside.drain(..) {
        let row = starts.partition_point(|start| *start <= offset) - 1;
        let column = offset - starts[row];
        places[which] = Place {
            row: first + row,
            column: column.min(width - 1),
            past: column >= width,
        };
    }
}
