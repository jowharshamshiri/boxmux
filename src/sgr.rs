//! SGR (Select Graphic Rendition, `ESC [ ... m`) parameters, read as a terminal reads them. The
//! renderer, which styles the text of boxes, and the terminal box's emulator both read them here,
//! each applying the operations to its own kind of style.
//!
//! `;` separates parameters and `:` separates a parameter's sub-parameters: `4:3` is one
//! parameter (a curly underline), not `4` and then `3` (italic), and `38:2::10:20:30` is one
//! parameter whose empty sub-parameter is the color space the color follows.

/// A color an SGR sequence selects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    /// One of the 256 indexed colors (`38;5;N`).
    Indexed(u8),
    /// A truecolor (`38;2;R;G;B`).
    Rgb(u8, u8, u8),
}

/// What one SGR parameter does to the style of the text after it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    /// `0`: back to the default style.
    Reset,
    Bold,
    Dim,
    Italic,
    /// `4` with any style but `4:0`, or `21`: single, double, curly and the rest alike.
    Underline,
    /// `5` or `6`.
    Blink,
    Reverse,
    Hidden,
    Strikethrough,
    /// `22`: neither bold nor dim.
    NormalIntensity,
    NoItalic,
    /// `24`, or `4:0`.
    NoUnderline,
    NoBlink,
    NoReverse,
    NoHidden,
    NoStrikethrough,
    Foreground(Color),
    Background(Color),
    /// `39`.
    DefaultForeground,
    /// `49`.
    DefaultBackground,
}

/// The parameters between `ESC [` and `m`, each with its sub-parameters. An empty parameter or
/// sub-parameter is 0, as a terminal reads it. A parameter that is not a number makes the rest of
/// the sequence meaningless, so the parameters before it are all there is.
pub fn parameters(text: &str) -> Vec<Vec<u16>> {
    let mut parameters = Vec::new();
    for parameter in text.split(';') {
        let values: Option<Vec<u16>> = parameter
            .split(':')
            .map(|value| {
                if value.is_empty() {
                    Some(0)
                } else {
                    value.parse().ok()
                }
            })
            .collect();
        match values {
            Some(values) => parameters.push(values),
            None => break,
        }
    }
    parameters
}

/// The operations `parameters` (each a parameter with its sub-parameters) stand for, in order.
/// No parameter at all is a reset. A parameter this terminal does not show (fonts, frames,
/// overlines, the underline color) does nothing, and an extended color whose parameters do not
/// name one changes nothing.
pub fn operations<P: AsRef<[u16]>>(parameters: &[P]) -> Vec<Op> {
    if parameters.is_empty() {
        return vec![Op::Reset];
    }
    let mut ops = Vec::new();
    let mut i = 0;
    while i < parameters.len() {
        let parameter = parameters[i].as_ref();
        i += 1;
        let Some(&code) = parameter.first() else {
            continue;
        };
        let op = match code {
            38 | 48 | 58 => {
                let color = if parameter.len() > 1 {
                    // The ITU form: the color is in this parameter's sub-parameters.
                    colon_color(&parameter[1..])
                } else {
                    // The color's values follow as parameters of their own.
                    let rest: Vec<u16> = parameters[i..]
                        .iter()
                        .map(|p| p.as_ref().first().copied().unwrap_or(0))
                        .collect();
                    let (color, used) = semicolon_color(&rest);
                    i += used;
                    color
                };
                match (code, color) {
                    (38, Some(color)) => Some(Op::Foreground(color)),
                    (48, Some(color)) => Some(Op::Background(color)),
                    // An unreadable color, or the underline color, which underlines here do not
                    // have: underlines take the text color.
                    _ => None,
                }
            }
            0 => Some(Op::Reset),
            1 => Some(Op::Bold),
            2 => Some(Op::Dim),
            3 => Some(Op::Italic),
            // `4:0` is "no underline"; every other style is an underline.
            4 if parameter.get(1) == Some(&0) => Some(Op::NoUnderline),
            4 | 21 => Some(Op::Underline),
            5 | 6 => Some(Op::Blink),
            7 => Some(Op::Reverse),
            8 => Some(Op::Hidden),
            9 => Some(Op::Strikethrough),
            22 => Some(Op::NormalIntensity),
            23 => Some(Op::NoItalic),
            24 => Some(Op::NoUnderline),
            25 => Some(Op::NoBlink),
            27 => Some(Op::NoReverse),
            28 => Some(Op::NoHidden),
            29 => Some(Op::NoStrikethrough),
            30..=37 => Some(Op::Foreground(Color::Indexed((code - 30) as u8))),
            39 => Some(Op::DefaultForeground),
            40..=47 => Some(Op::Background(Color::Indexed((code - 40) as u8))),
            49 => Some(Op::DefaultBackground),
            90..=97 => Some(Op::Foreground(Color::Indexed((code - 90 + 8) as u8))),
            100..=107 => Some(Op::Background(Color::Indexed((code - 100 + 8) as u8))),
            _ => None,
        };
        ops.extend(op);
    }
    ops
}

fn byte(values: &[u16], i: usize) -> Option<u8> {
    values.get(i).and_then(|&v| u8::try_from(v).ok())
}

/// The color in the sub-parameters after `38`, `48` or `58`: `5:N`, `2:R:G:B`, or `2:S:R:G:B`
/// with the color space `S` (often left empty) before the color.
fn colon_color(values: &[u16]) -> Option<Color> {
    match values.first()? {
        5 => byte(values, 1).map(Color::Indexed),
        2 => {
            let start = if values.len() >= 5 { 2 } else { 1 };
            Some(Color::Rgb(
                byte(values, start)?,
                byte(values, start + 1)?,
                byte(values, start + 2)?,
            ))
        }
        _ => None,
    }
}

/// The color in the parameters after `38`, `48` or `58`, and how many of them it takes: `5;N`
/// takes two and `2;R;G;B` four, or as many as there are; any other kind takes itself alone.
fn semicolon_color(values: &[u16]) -> (Option<Color>, usize) {
    let (color, used) = match values.first() {
        None => (None, 0),
        Some(5) => (byte(values, 1).map(Color::Indexed), 2),
        Some(2) => (
            match (byte(values, 1), byte(values, 2), byte(values, 3)) {
                (Some(r), Some(g), Some(b)) => Some(Color::Rgb(r, g, b)),
                _ => None,
            },
            4,
        ),
        Some(_) => (None, 1),
    };
    (color, used.min(values.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ops(text: &str) -> Vec<Op> {
        operations(&parameters(text))
    }

    #[test]
    fn nothing_is_a_reset_and_an_empty_parameter_is_zero() {
        assert_eq!(ops(""), vec![Op::Reset]);
        assert_eq!(ops(";1"), vec![Op::Reset, Op::Bold]);
    }

    #[test]
    fn sub_parameters_stay_with_their_parameter() {
        assert_eq!(ops("4:3"), vec![Op::Underline]);
        assert_eq!(ops("4:0"), vec![Op::NoUnderline]);
        assert_eq!(ops("4:3;3"), vec![Op::Underline, Op::Italic]);
        assert_eq!(
            ops("38:2::10:20:30;48:2:1:2:3"),
            vec![
                Op::Foreground(Color::Rgb(10, 20, 30)),
                Op::Background(Color::Rgb(1, 2, 3))
            ]
        );
        assert_eq!(ops("48:5:99"), vec![Op::Background(Color::Indexed(99))]);
    }

    #[test]
    fn semicolon_colors_take_their_parameters() {
        assert_eq!(
            ops("38;5;196;1"),
            vec![Op::Foreground(Color::Indexed(196)), Op::Bold]
        );
        assert_eq!(
            ops("48;2;10;20;30;4"),
            vec![Op::Background(Color::Rgb(10, 20, 30)), Op::Underline]
        );
    }

    #[test]
    fn the_underline_color_is_read_and_shows_nothing() {
        // Its values are not codes of their own: 2 would be dim.
        assert_eq!(ops("58;2;1;2;3;1"), vec![Op::Bold]);
        assert_eq!(ops("58:2::1:2:3;1"), vec![Op::Bold]);
    }

    #[test]
    fn an_unreadable_color_changes_nothing_and_the_rest_still_applies() {
        assert_eq!(ops("38;5;300;1"), vec![Op::Bold]);
        assert_eq!(ops("38;7;1"), vec![Op::Bold]);
        assert_eq!(ops("38;2;1"), vec![]);
    }

    #[test]
    fn a_parameter_that_is_no_number_ends_the_sequence() {
        assert_eq!(ops("1;x;3"), vec![Op::Bold]);
    }
}
