//! The text of a text field and everything that edits it: the cursor, the selection, the rows
//! the text is laid out in, and undo. It knows no keys and no screen; the runtime turns key
//! presses, pastes and the mouse into the calls here.
//!
//! Places in the text are byte offsets at the edges of grapheme clusters ([`crate::width`]), so
//! the cursor never stands inside what a reader takes for one character.

use crate::width::{clusters, width, Glyph};
use std::ops::Range;

/// Columns a tab is shown as.
const TAB_WIDTH: usize = 4;

/// Where the cursor moves to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motion {
    Left,
    Right,
    WordLeft,
    WordRight,
    Up,
    Down,
    PageUp,
    PageDown,
    RowStart,
    RowEnd,
    LineStart,
    LineEnd,
    Start,
    End,
}

/// What a click selects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Character,
    Word,
    Line,
}

/// A character on a row: where it is in the text and the columns it takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    pub at: usize,
    pub glyph: Glyph,
    pub columns: usize,
}

/// A row the text is laid out in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// The row's text, the newline that ends it left out.
    pub range: Range<usize>,
    pub cells: Vec<Cell>,
    /// Whether the line goes on in the next row.
    pub wraps: bool,
}

impl Row {
    /// The column place `at` is at.
    fn column_of(&self, at: usize) -> usize {
        self.cells
            .iter()
            .take_while(|cell| cell.at < at)
            .map(|cell| cell.columns)
            .sum()
    }

    /// The place at `column`: before the character there, or the last place of the row when the
    /// column is past it. The end of a row whose line goes on is the next row's start, so its
    /// last place is before its last character.
    fn place_at(&self, column: usize) -> usize {
        let mut passed = 0;
        for cell in &self.cells {
            passed += cell.columns;
            if column < passed {
                return cell.at;
            }
        }
        match self.cells.last() {
            Some(last) if self.wraps => last.at,
            _ => self.range.end,
        }
    }
}

/// One change: what it took out and put in at `at`, and where the cursor was before it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Edit {
    at: usize,
    removed: String,
    inserted: String,
    cursor: usize,
    anchor: Option<usize>,
    /// Typed or erased a character at a time: the next such change may join this one.
    joins: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Editor {
    text: String,
    cursor: usize,
    /// The other end of the selection from the cursor.
    anchor: Option<usize>,
    /// The column Up and Down keep to over shorter rows.
    goal: Option<usize>,
    undo: Vec<Edit>,
    redo: Vec<Edit>,
}

impl Editor {
    /// An editor holding `text`, the cursor at its end.
    pub fn new(text: &str) -> Editor {
        let text = cleaned(text);
        Editor {
            cursor: text.len(),
            text,
            ..Editor::default()
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn is_blank(&self) -> bool {
        self.text.trim().is_empty()
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// The selected part of the text, when any is.
    pub fn selection(&self) -> Option<Range<usize>> {
        let anchor = self.anchor.filter(|anchor| *anchor != self.cursor)?;
        Some(anchor.min(self.cursor)..anchor.max(self.cursor))
    }

    pub fn selected_text(&self) -> Option<&str> {
        self.selection().map(|range| &self.text[range])
    }

    pub fn clear_selection(&mut self) {
        self.anchor = None;
    }

    /// The text laid out in rows of at most `columns` columns, broken after spaces where it can
    /// be and inside words longer than a row. The space a row is broken after may stand one
    /// column past the width. The last row is empty when the text ends with a newline.
    pub fn rows(&self, columns: usize) -> Vec<Row> {
        let columns = columns.max(2);
        let mut rows = Vec::new();
        let mut start = 0;
        for line in self.text.split('\n') {
            lay_out(line, start, columns, &mut rows);
            start += line.len() + 1;
        }
        rows
    }

    /// The row and column the cursor is at in `rows`.
    pub fn cursor_cell(&self, rows: &[Row]) -> (usize, usize) {
        cell_of(rows, self.cursor)
    }

    /// Moves the cursor, in a field `columns` wide and `height` rows high, and selects what it
    /// passes when `select`. Without it, a move left or right from a selection goes to its end.
    pub fn go(&mut self, motion: Motion, select: bool, columns: usize, height: usize) {
        let selected = self.selection();
        if select {
            self.anchor = self.anchor.or(Some(self.cursor));
        } else {
            self.anchor = None;
        }
        let vertical = match motion {
            Motion::Up => Some(-1),
            Motion::Down => Some(1),
            Motion::PageUp => Some(-(height.saturating_sub(1).max(1) as isize)),
            Motion::PageDown => Some(height.saturating_sub(1).max(1) as isize),
            _ => None,
        };
        if let Some(by) = vertical {
            self.go_rows(by, columns);
            return;
        }
        self.goal = None;
        self.cursor = match (motion, selected.filter(|_| !select)) {
            (Motion::Left, Some(range)) => range.start,
            (Motion::Right, Some(range)) => range.end,
            _ => self.target(motion, columns),
        };
    }

    fn go_rows(&mut self, by: isize, columns: usize) {
        let rows = self.rows(columns);
        let (row, column) = self.cursor_cell(&rows);
        let goal = self.goal.unwrap_or(column);
        let wanted = row as isize + by;
        // Past the first or last row the cursor goes to the end of the text.
        self.cursor = if wanted < 0 && row == 0 {
            0
        } else if wanted >= rows.len() as isize && row + 1 == rows.len() {
            self.text.len()
        } else {
            rows[wanted.clamp(0, rows.len() as isize - 1) as usize].place_at(goal)
        };
        self.goal = Some(goal);
    }

    fn target(&self, motion: Motion, columns: usize) -> usize {
        let (before, after) = self.text.split_at(self.cursor);
        match motion {
            Motion::Left => before.len() - clusters(before).next_back().map_or(0, str::len),
            Motion::Right => self.cursor + clusters(after).next().map_or(0, str::len),
            Motion::WordLeft => {
                let word = |c: char| is_word(c);
                before
                    .trim_end_matches(|c| !word(c))
                    .trim_end_matches(word)
                    .len()
            }
            Motion::WordRight => {
                let word = |c: char| is_word(c);
                let rest = after
                    .trim_start_matches(|c| !word(c))
                    .trim_start_matches(word);
                self.text.len() - rest.len()
            }
            Motion::RowStart | Motion::RowEnd => {
                let rows = self.rows(columns);
                let row = &rows[self.cursor_cell(&rows).0];
                if motion == Motion::RowStart {
                    row.range.start
                } else {
                    row.place_at(usize::MAX)
                }
            }
            Motion::LineStart => before.rfind('\n').map_or(0, |newline| newline + 1),
            Motion::LineEnd => self.cursor + after.find('\n').unwrap_or(after.len()),
            Motion::Start => 0,
            Motion::End => self.text.len(),
            Motion::Up | Motion::Down | Motion::PageUp | Motion::PageDown => {
                unreachable!("moved by rows in `go`")
            }
        }
    }

    /// Types `text` at the cursor, over the selection.
    pub fn insert(&mut self, text: &str, pasted: bool) {
        let text = cleaned(text);
        let range = self.selection().unwrap_or(self.cursor..self.cursor);
        if text.is_empty() && range.is_empty() {
            return;
        }
        let joins = !pasted && range.is_empty() && text != "\n";
        self.replace(range, &text, joins);
    }

    /// Deletes the selection, or else from the cursor to where `motion` takes it. Returns
    /// whether there was anything to delete.
    pub fn delete(&mut self, motion: Motion, columns: usize) -> bool {
        let range = self.selection().unwrap_or_else(|| {
            let to = self.target(motion, columns);
            // At the edge of a line, deleting the rest of it joins it to its neighbour.
            let to = match motion {
                Motion::LineStart | Motion::LineEnd if to == self.cursor => {
                    let one = if motion == Motion::LineStart {
                        Motion::Left
                    } else {
                        Motion::Right
                    };
                    self.target(one, columns)
                }
                _ => to,
            };
            to.min(self.cursor)..to.max(self.cursor)
        });
        if range.is_empty() {
            return false;
        }
        let joins = self.selection().is_none() && matches!(motion, Motion::Left | Motion::Right);
        self.replace(range, "", joins);
        true
    }

    /// Puts `text` in place of everything, as one change that can be undone.
    pub fn set_text(&mut self, text: &str) {
        let text = cleaned(text);
        if text != self.text {
            self.replace(0..self.text.len(), &text, false);
        }
    }

    fn replace(&mut self, range: Range<usize>, inserted: &str, joins: bool) {
        let edit = Edit {
            at: range.start,
            removed: self.text[range.clone()].to_string(),
            inserted: inserted.to_string(),
            cursor: self.cursor,
            anchor: self.anchor,
            joins,
        };
        self.text.replace_range(range, inserted);
        self.cursor = edit.at + inserted.len();
        // A mark typed after a letter is part of its character, which the cursor stands after.
        self.cursor = self.at_edge(self.cursor);
        self.anchor = None;
        self.goal = None;
        self.redo.clear();
        let taken_in = self.undo.last_mut().is_some_and(|last| last.take_in(&edit));
        if !taken_in {
            self.undo.push(edit);
        }
    }

    /// `at`, or the next edge between characters when `at` is inside one.
    fn at_edge(&self, at: usize) -> usize {
        let mut edge = 0;
        for cluster in clusters(&self.text) {
            if edge >= at {
                break;
            }
            edge += cluster.len();
        }
        edge
    }

    /// Takes back the last change. Returns whether there was one.
    pub fn undo(&mut self) -> bool {
        let Some(mut edit) = self.undo.pop() else {
            return false;
        };
        self.text
            .replace_range(edit.at..edit.at + edit.inserted.len(), &edit.removed);
        self.cursor = edit.cursor;
        self.anchor = edit.anchor;
        self.goal = None;
        edit.joins = false;
        self.redo.push(edit);
        true
    }

    /// Makes the change taken back last again. Returns whether there was one.
    pub fn redo(&mut self) -> bool {
        let Some(edit) = self.redo.pop() else {
            return false;
        };
        self.text
            .replace_range(edit.at..edit.at + edit.removed.len(), &edit.inserted);
        self.cursor = self.at_edge(edit.at + edit.inserted.len());
        self.anchor = None;
        self.goal = None;
        self.undo.push(edit);
        true
    }

    /// The place at `column` of row `row` of the text laid out `columns` wide; the nearest one
    /// when the text has none there.
    pub fn place_at(&self, row: usize, column: usize, columns: usize) -> usize {
        let rows = self.rows(columns);
        match rows.get(row) {
            Some(row) => row.place_at(column),
            None => self.text.len(),
        }
    }

    /// The character, word or line at `at`.
    pub fn unit_at(&self, at: usize, unit: Unit) -> Range<usize> {
        match unit {
            Unit::Character => at..at,
            Unit::Word => {
                let Some(here) = self.text[at..].chars().next().filter(|c| *c != '\n') else {
                    return at..at;
                };
                let same = |c: char| kind_of(c) == kind_of(here) && c != '\n';
                let start = self.text[..at].trim_end_matches(same).len();
                let end = self.text.len() - self.text[at..].trim_start_matches(same).len();
                start..end
            }
            Unit::Line => {
                let start = self.text[..at].rfind('\n').map_or(0, |newline| newline + 1);
                let end = self.text[at..]
                    .find('\n')
                    .map_or(self.text.len(), |n| at + n);
                start..end
            }
        }
    }

    /// Selects from `from` to `to`, the cursor at the end further from `from`.
    pub fn select(&mut self, from: &Range<usize>, to: &Range<usize>) {
        self.goal = None;
        if to.start < from.start {
            self.anchor = Some(from.end);
            self.cursor = to.start;
        } else {
            self.anchor = Some(from.start);
            self.cursor = to.end.max(from.end);
        }
    }

    /// Selects from where the selection began, or the cursor is, to `to`.
    pub fn extend_to(&mut self, to: usize) {
        self.goal = None;
        self.anchor = self.anchor.or(Some(self.cursor));
        self.cursor = to;
    }
}

impl Edit {
    /// Makes `next` part of this change when both are typing, or both erasing, next to each
    /// other: undo takes a word at a time, a new one beginning after white space.
    fn take_in(&mut self, next: &Edit) -> bool {
        if !self.joins || !next.joins {
            return false;
        }
        let typed = self.removed.is_empty() && next.removed.is_empty();
        let erased = self.inserted.is_empty() && next.inserted.is_empty();
        if typed && next.at == self.at + self.inserted.len() {
            let ends = self.inserted.ends_with(char::is_whitespace);
            if ends && !next.inserted.starts_with(char::is_whitespace) {
                return false;
            }
            self.inserted.push_str(&next.inserted);
        } else if erased && next.at + next.removed.len() == self.at {
            self.at = next.at;
            self.removed.insert_str(0, &next.removed);
        } else if erased && next.at == self.at {
            self.removed.push_str(&next.removed);
        } else {
            return false;
        }
        true
    }
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || width_zero(c)
}

/// A combining mark or joiner, which belongs to the character before it.
fn width_zero(c: char) -> bool {
    !c.is_control() && width(c.encode_utf8(&mut [0; 4])) == 0
}

/// 0 for white space, 1 for the characters of a word, 2 for the rest.
fn kind_of(c: char) -> u8 {
    match c {
        c if c.is_whitespace() => 0,
        c if is_word(c) => 1,
        _ => 2,
    }
}

/// `text` as a field holds it: each line ended by a newline alone, and no control character but
/// newlines and tabs.
pub fn cleaned(text: &str) -> String {
    text.replace("\r\n", "\n")
        .replace('\r', "\n")
        .chars()
        .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
        .collect()
}

/// The row and column place `at` of the text is at in `rows`.
pub fn cell_of(rows: &[Row], at: usize) -> (usize, usize) {
    let row = rows
        .partition_point(|row| row.range.start <= at)
        .saturating_sub(1);
    (row, rows[row].column_of(at))
}

/// Adds the rows of `line`, which begins at `start` in the text, to `rows`.
fn lay_out(line: &str, start: usize, columns: usize, rows: &mut Vec<Row>) {
    let mut cells: Vec<Cell> = Vec::new();
    let mut used = 0;
    let mut row_start = start;
    // Where in `cells` the row can be broken: after the last space.
    let mut break_at: Option<usize> = None;
    let mut at = start;
    for cluster in clusters(line) {
        let (glyph, taken) = match cluster {
            "\t" => (Glyph::SPACE, TAB_WIDTH.min(columns)),
            cluster => (Glyph::new(cluster), width(cluster)),
        };
        let space = matches!(cluster, " " | "\t");
        // A single space may hang over the edge: the word before it fills the row.
        let hangs = cluster == " " && used == columns;
        if used + taken > columns && !hangs && !cells.is_empty() {
            let rest = cells.split_off(break_at.unwrap_or(cells.len()));
            let next = rest.first().map_or(at, |cell| cell.at);
            rows.push(Row {
                range: row_start..next,
                cells: std::mem::replace(&mut cells, rest),
                wraps: true,
            });
            row_start = next;
            used = cells.iter().map(|cell| cell.columns).sum();
            break_at = None;
        }
        cells.push(Cell {
            at,
            glyph,
            columns: taken,
        });
        used += taken;
        if space {
            break_at = Some(cells.len());
        }
        at += cluster.len();
    }
    rows.push(Row {
        range: row_start..start + line.len(),
        cells,
        wraps: false,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rows of `editor` at `columns`, as text.
    fn rows(editor: &Editor, columns: usize) -> Vec<String> {
        let rows = editor.rows(columns);
        rows.iter()
            .map(|row| editor.text()[row.range.clone()].to_string())
            .collect()
    }

    /// An editor of `text` with the cursor where `|` stands in it.
    fn at(text: &str) -> Editor {
        let cursor = text.find('|').expect("the cursor is marked");
        let mut editor = Editor::new(&text.replacen('|', "", 1));
        editor.cursor = cursor;
        editor
    }

    /// The text of `editor` with its cursor marked, and its selection in brackets.
    fn marked(editor: &Editor) -> String {
        let mut text = editor.text().to_string();
        let mut marks = vec![(editor.cursor(), "|")];
        if let Some(range) = editor.selection() {
            marks.push((range.end, "]"));
            marks.push((range.start, "["));
        }
        marks.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
        for (at, mark) in marks {
            text.insert_str(at, mark);
        }
        text
    }

    fn moved(text: &str, motion: Motion) -> String {
        let mut editor = at(text);
        editor.go(motion, false, 10, 3);
        marked(&editor)
    }

    #[test]
    fn text_is_laid_out_by_words_and_every_place_has_a_row() {
        let editor = Editor::new("one two three\n\nabcdefghijklm  x\n");
        assert_eq!(
            rows(&editor, 8),
            ["one two ", "three", "", "abcdefgh", "ijklm  x", ""]
        );
        // The space after a word that fills its row stays on that row.
        assert_eq!(rows(&Editor::new("exactly8 and"), 8), ["exactly8 ", "and"]);
        assert_eq!(rows(&Editor::new("日本語です"), 5), ["日本", "語で", "す"]);
        assert_eq!(rows(&Editor::new(""), 8), [""]);
        // Joined, the rows are the text, whatever the width.
        for columns in 2..20 {
            let joined: Vec<String> = editor
                .rows(columns)
                .iter()
                .map(|row| {
                    let end = if row.wraps { "" } else { "\n" };
                    format!("{}{}", &editor.text()[row.range.clone()], end)
                })
                .collect();
            assert_eq!(
                joined.concat(),
                format!("{}\n", editor.text()),
                "at {columns}"
            );
        }
    }

    #[test]
    fn the_arrows_move_by_characters_over_lines() {
        assert_eq!(moved("ab\n|cd", Motion::Left), "ab|\ncd");
        assert_eq!(moved("ab|\ncd", Motion::Right), "ab\n|cd");
        assert_eq!(moved("|ab", Motion::Left), "|ab");
        assert_eq!(moved("ab|", Motion::Right), "ab|");
        // What a reader takes for one character is passed at once.
        assert_eq!(moved("e\u{301}👍🏽|x", Motion::Left), "e\u{301}|👍🏽x");
        assert_eq!(moved("|e\u{301}x", Motion::Right), "e\u{301}|x");
        assert_eq!(moved("سل|ام", Motion::Right), "سلا|م");
    }

    #[test]
    fn up_and_down_move_by_rows_as_shown_and_keep_their_column() {
        let mut editor = at("abcdef|gh\nab\nabcdefgh ijklmnop");
        editor.go(Motion::Down, false, 10, 3);
        assert_eq!(marked(&editor), "abcdefgh\nab|\nabcdefgh ijklmnop");
        editor.go(Motion::Down, false, 10, 3);
        assert_eq!(marked(&editor), "abcdefgh\nab\nabcdef|gh ijklmnop");
        editor.go(Motion::Down, false, 10, 3);
        assert_eq!(marked(&editor), "abcdefgh\nab\nabcdefgh ijklmn|op");
        // Past the last row it goes to the end, and past the first to the start.
        editor.go(Motion::Down, false, 10, 3);
        assert_eq!(marked(&editor), "abcdefgh\nab\nabcdefgh ijklmnop|");
        editor.go(Motion::PageUp, false, 10, 3);
        editor.go(Motion::PageUp, false, 10, 3);
        editor.go(Motion::Up, false, 10, 3);
        assert_eq!(editor.cursor(), 0);
    }

    #[test]
    fn home_and_end_go_to_the_ends_of_the_row_and_of_the_text() {
        assert_eq!(
            moved("abcdefgh ijk|lmnop", Motion::RowStart),
            "abcdefgh |ijklmnop"
        );
        assert_eq!(
            moved("abcd|efgh ijklmnop", Motion::RowEnd),
            "abcdefgh| ijklmnop"
        );
        assert_eq!(moved("abc\nd|ef\nghi", Motion::RowEnd), "abc\ndef|\nghi");
        assert_eq!(moved("abc\nd|ef\nghi", Motion::Start), "|abc\ndef\nghi");
        assert_eq!(moved("abc\nd|ef\nghi", Motion::End), "abc\ndef\nghi|");
    }

    #[test]
    fn words_are_moved_by_over_lines_and_punctuation() {
        assert_eq!(moved("one, two|", Motion::WordLeft), "one, |two");
        assert_eq!(moved("one, |two", Motion::WordLeft), "|one, two");
        assert_eq!(moved("one\n  |two", Motion::WordLeft), "|one\n  two");
        assert_eq!(moved("|one, two", Motion::WordRight), "one|, two");
        assert_eq!(moved("one|, été x", Motion::WordRight), "one, été| x");
    }

    #[test]
    fn deleting_goes_over_lines_and_takes_the_selection_first() {
        let deleted = |text: &str, motion| {
            let mut editor = at(text);
            editor.delete(motion, 10);
            marked(&editor)
        };
        assert_eq!(deleted("ab\n|cd", Motion::Left), "ab|cd");
        assert_eq!(deleted("ab|\ncd", Motion::Right), "ab|cd");
        assert_eq!(deleted("one two|", Motion::WordLeft), "one |");
        assert_eq!(deleted("|one two", Motion::WordRight), "| two");
        assert_eq!(deleted("x\none two|!", Motion::LineStart), "x\n|!");
        assert_eq!(deleted("x|yz\nnext", Motion::LineEnd), "x|\nnext");
        assert_eq!(deleted("x|\nnext", Motion::LineEnd), "x|next");
        assert_eq!(deleted("|", Motion::Left), "|");
        let mut editor = at("one |two three");
        editor.go(Motion::WordRight, true, 20, 3);
        assert_eq!(marked(&editor), "one [two]| three");
        editor.delete(Motion::Left, 20);
        assert_eq!(marked(&editor), "one | three");
    }

    #[test]
    fn typing_replaces_the_selection_and_a_plain_move_ends_it_at_its_side() {
        let mut editor = at("one |two");
        editor.go(Motion::End, true, 20, 3);
        editor.insert("2", false);
        assert_eq!(marked(&editor), "one 2|");
        let select = |editor: &mut Editor| editor.go(Motion::WordLeft, true, 20, 3);
        let mut editor = at("one two| three");
        select(&mut editor);
        editor.go(Motion::Right, false, 20, 3);
        assert_eq!(marked(&editor), "one two| three");
        select(&mut editor);
        editor.go(Motion::Left, false, 20, 3);
        assert_eq!(marked(&editor), "one |two three");
    }

    #[test]
    fn undo_takes_back_a_word_a_paste_or_a_deletion_at_a_time_and_redo_makes_it_again() {
        let mut editor = Editor::new("");
        for c in "one two".chars() {
            editor.insert(&c.to_string(), false);
        }
        editor.insert(" pasted\nlines", true);
        editor.delete(Motion::Left, 20);
        editor.delete(Motion::Left, 20);
        let states = [
            "one two pasted\nlin",
            "one two pasted\nlines",
            "one two",
            "one ",
            "",
        ];
        assert_eq!(editor.text(), states[0]);
        for state in &states[1..] {
            assert!(editor.undo());
            assert_eq!(editor.text(), *state);
        }
        assert!(!editor.undo());
        for state in states[..4].iter().rev() {
            assert!(editor.redo());
            assert_eq!(editor.text(), *state);
        }
        assert!(!editor.redo());
        // A new change ends what could be made again.
        editor.undo();
        editor.insert("!", false);
        assert!(!editor.redo());
        assert_eq!(editor.text(), "one two pasted\nlines!");
    }

    #[test]
    fn a_mark_typed_after_a_letter_joins_it() {
        let mut editor = at("e|x");
        editor.insert("\u{301}", false);
        assert_eq!(marked(&editor), "e\u{301}|x");
        editor.delete(Motion::Left, 10);
        assert_eq!(marked(&editor), "|x");
    }

    #[test]
    fn pasted_text_keeps_its_lines_and_tabs_and_loses_control_characters() {
        let mut editor = Editor::new("");
        editor.insert("a\r\nb\rc\td\u{1b}[31m\u{7}\u{0}e", true);
        assert_eq!(editor.text(), "a\nb\nc\td[31me");
        assert_eq!(editor.cursor_cell(&editor.rows(40)), (2, 11));
    }

    #[test]
    fn a_click_finds_its_place_and_words_and_lines_are_found_around_it() {
        let editor = Editor::new("one two\nthree");
        assert_eq!(editor.place_at(0, 5, 20), 5);
        assert_eq!(editor.place_at(0, 99, 20), 7);
        assert_eq!(editor.place_at(1, 2, 20), 10);
        assert_eq!(editor.place_at(9, 0, 20), 13);
        assert_eq!(&editor.text()[editor.unit_at(5, Unit::Word)], "two");
        assert_eq!(&editor.text()[editor.unit_at(10, Unit::Line)], "three");
        let mut editor = editor;
        let (from, to) = (editor.unit_at(5, Unit::Word), editor.unit_at(1, Unit::Word));
        editor.select(&from, &to);
        assert_eq!(marked(&editor), "[|one two]\nthree");
    }
}
