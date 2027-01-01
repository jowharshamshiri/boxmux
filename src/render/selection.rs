//! What is selected in a box's text, as places in the text rather than on the screen: a
//! selection stays on its words as the box scrolls, is resized or gets more output.

use super::styled::StyledGlyph;
use crate::terminal::RowOrigin;
use std::ops::Range;

/// A place in a box's text: a line, counted from the first, and a column of that line as if it
/// were never wrapped. In a terminal the line is the terminal's ([`RowOrigin`]).
pub type Spot = RowOrigin;

/// The text from one spot up to another.
pub type Span = Range<Spot>;

pub fn spot(line: usize, offset: usize) -> Spot {
    Spot { line, offset }
}

/// The span that holds both `a` and `b`.
pub fn joined(a: &Span, b: &Span) -> Span {
    a.start.min(b.start)..a.end.max(b.end)
}

/// A row of a box's content as it is laid out, in view or not.
#[derive(Debug, Clone)]
pub struct LaidRow {
    /// What the row shows: a lead that is no part of the text, such as a menu's marker, then
    /// text.
    pub glyphs: Vec<StyledGlyph>,
    /// Columns of the lead.
    pub lead: usize,
    /// Where the row's text begins.
    pub at: Spot,
    /// The menu entry the row shows.
    pub choice: Option<usize>,
}

impl LaidRow {
    /// The glyphs of the row's text with the span each covers.
    fn text(&self) -> impl Iterator<Item = (&StyledGlyph, Span)> {
        let (mut column, lead, at) = (0, self.lead, self.at);
        self.glyphs.iter().filter_map(move |glyph| {
            let start = column;
            column += glyph.width();
            let from = at.offset + start.checked_sub(lead)?;
            Some((
                glyph,
                spot(at.line, from)..spot(at.line, from + glyph.width()),
            ))
        })
    }

    /// Where the row's text ends.
    fn end(&self) -> Spot {
        self.text().last().map_or(self.at, |(_, span)| span.end)
    }

    /// What is at column `column` of the row, counted with the lead: the span of the character
    /// there, or the empty span at the end the column is past.
    pub fn span_at(&self, column: usize) -> Span {
        let wanted = self.at.offset + column.saturating_sub(self.lead);
        self.text()
            .map(|(_, span)| span)
            .find(|span| span.end.offset > wanted)
            .unwrap_or(self.end()..self.end())
    }
}

/// How the text of a box ends its lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineEnds {
    /// Lines are kept as they are.
    AsWritten,
    /// The blanks at a line's end only fill its row.
    Filled,
}

/// The text of `span` as it was written: the rows of a wrapped line joined, with the spaces
/// left out where it wrapped, and a newline between lines.
pub fn text_of(rows: &[LaidRow], span: &Span, ends: LineEnds) -> String {
    let mut out = String::new();
    let mut line = String::new();
    // The line being taken, and where the text last taken of it ended.
    let mut taking: Option<usize> = None;
    let mut last: Option<Spot> = None;
    let finish = |line: &mut String, out: &mut String| {
        out.push_str(match ends {
            LineEnds::AsWritten => line,
            LineEnds::Filled => line.trim_end_matches(' '),
        });
        line.clear();
    };
    for row in rows {
        if row.at.line < span.start.line || row.at.line > span.end.line || row.at >= span.end {
            continue;
        }
        if taking.is_some_and(|line| line != row.at.line) {
            finish(&mut line, &mut out);
            out.push('\n');
            last = None;
        }
        taking = Some(row.at.line);
        for (glyph, covered) in row.text() {
            if covered.start < span.start || covered.start >= span.end {
                continue;
            }
            // The spaces a line was wrapped at are in no row.
            let wrapped = last.map_or(0, |last| covered.start.offset.saturating_sub(last.offset));
            line.extend(std::iter::repeat_n(' ', wrapped));
            glyph.glyph.push_to(&mut line);
            last = Some(covered.end);
        }
    }
    finish(&mut line, &mut out);
    out
}

/// Characters that end a word, beside white space. Every other one, such as those of a path or
/// an address, is part of a word.
const WORD_ENDS: &str = "{[()]}<>\"'`,;│┃|";

#[derive(PartialEq, Eq)]
enum Kind {
    Blank,
    End,
    Word,
}

fn kind_of(glyph: &StyledGlyph) -> Kind {
    let text = glyph.glyph.to_string();
    match text.chars().next() {
        Some(c) if c.is_whitespace() => Kind::Blank,
        Some(c) if WORD_ENDS.contains(c) => Kind::End,
        _ => Kind::Word,
    }
}

/// The word at `at`, over the rows its line is wrapped in; a character that ends words is one
/// by itself, and so is a run of blanks.
pub fn word_at(rows: &[LaidRow], at: &Span) -> Span {
    let line: Vec<(Kind, Span)> = rows
        .iter()
        .filter(|row| row.at.line == at.start.line)
        .flat_map(LaidRow::text)
        .map(|(glyph, span)| (kind_of(glyph), span))
        .collect();
    let Some(here) = line.iter().position(|(_, span)| span.start == at.start) else {
        return at.clone();
    };
    let same = |a: usize, b: usize| {
        // Spaces left out at a wrap part the words on its two sides.
        line[a].0 == line[b].0 && line[a].0 != Kind::End && line[a].1.end == line[b].1.start
    };
    let mut first = here;
    while first > 0 && same(first - 1, first) {
        first -= 1;
    }
    let mut last = here;
    while last + 1 < line.len() && same(last, last + 1) {
        last += 1;
    }
    line[first].1.start..line[last].1.end
}

/// The whole line at `at`, over all the rows it is wrapped in.
pub fn line_at(rows: &[LaidRow], at: &Span) -> Span {
    let end = rows
        .iter()
        .filter(|row| row.at.line == at.start.line)
        .map(LaidRow::end)
        .max();
    spot(at.start.line, 0)..end.unwrap_or(at.end)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::screen::Style;
    use crate::render::styled::styled_glyphs;

    /// Rows of (line, offset, text), as a wrapped content is laid out.
    fn rows(rows: &[(usize, usize, &str)]) -> Vec<LaidRow> {
        rows.iter()
            .map(|&(line, offset, text)| LaidRow {
                glyphs: styled_glyphs(text, Style::default()),
                lead: 0,
                at: spot(line, offset),
                choice: None,
            })
            .collect()
    }

    #[test]
    fn wrapped_rows_are_joined_with_the_spaces_they_were_wrapped_at() {
        let rows = rows(&[
            (0, 0, "one two"),
            (0, 9, "three"),
            (1, 0, ""),
            (2, 0, "end  "),
        ]);
        let all = spot(0, 0)..spot(2, 5);
        let text = text_of(&rows, &all, LineEnds::AsWritten);
        assert_eq!(text, "one two  three\n\nend  ");
        let text = text_of(&rows, &all, LineEnds::Filled);
        assert_eq!(text, "one two  three\n\nend");
        let part = |from, to| text_of(&rows, &(from..to), LineEnds::AsWritten);
        assert_eq!(part(spot(0, 4), spot(0, 11)), "two  th");
        // Begun in a later row of the line, and at the end of a line.
        assert_eq!(part(spot(0, 9), spot(0, 14)), "three");
        assert_eq!(part(spot(0, 14), spot(2, 3)), "\n\nend");
    }

    #[test]
    fn a_word_runs_over_a_wrap_and_holds_a_path() {
        let rows = rows(&[(0, 0, "see (/usr/lo"), (0, 12, "cal/日本.txt) now")]);
        let word = |offset| {
            let row = usize::from(offset >= 12);
            let at = rows[row].span_at(offset - rows[row].at.offset);
            text_of(&rows, &word_at(&rows, &at), LineEnds::AsWritten)
        };
        assert_eq!(word(7), "/usr/local/日本.txt");
        assert_eq!(word(17), "/usr/local/日本.txt");
        assert_eq!(word(4), "(");
        assert_eq!(word(3), " ");
        assert_eq!(word(0), "see");
        let line = line_at(&rows, &rows[1].span_at(2));
        assert_eq!(line, spot(0, 0)..rows[1].end());
    }

    #[test]
    fn either_half_of_a_two_column_character_is_the_whole_of_it() {
        let rows = rows(&[(0, 0, "a日b")]);
        assert_eq!(rows[0].span_at(1), spot(0, 1)..spot(0, 3));
        assert_eq!(rows[0].span_at(2), spot(0, 1)..spot(0, 3));
        assert_eq!(rows[0].span_at(9), spot(0, 4)..spot(0, 4));
    }
}
