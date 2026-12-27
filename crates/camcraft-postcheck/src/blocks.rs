//! Splits a program into blocks so that no text of a line is lost: `;` ends a block on the controls
//! with a fact for it and starts a comment on the others, and a comment that is never closed is
//! found. Comment format from RS-274/NGC (NIST IR 6556, section 3.3.4) and the cited facts; our own
//! code.

use std::borrow::Cow;

use camcraft_nclint::token::{Block, lines, tokenize};

/// The blocks of `program`. With `semicolon_ends`, one line can hold more than one block; each has
/// the number of its line.
pub(crate) fn read(program: &str, semicolon_ends: bool) -> Vec<Block> {
    if !semicolon_ends {
        return tokenize(program);
    }
    let mut out = Vec::new();
    for (n, line) in lines(program).enumerate() {
        let mut comment = false;
        let parts = line.split(|c| {
            match c {
                '(' => comment = true,
                ')' => comment = false,
                _ => {}
            }
            c == ';' && !comment
        });
        for mut b in parts.flat_map(tokenize) {
            b.line = n + 1;
            out.push(b);
        }
    }
    out
}

/// The text before and after the `(` of a comment that the line does not close.
pub(crate) fn open_comment(text: &str) -> Option<(&str, &str)> {
    let mut open = None;
    for (i, c) in text.char_indices() {
        match (open, c) {
            (Some(_), ')') => open = None,
            (None, '(') => open = Some(i),
            (None, ';') => return None,
            _ => {}
        }
    }
    open.map(|i| (&text[..i], &text[i + 1..]))
}

/// The line with the text of an open comment read as program text: what the line may do when the
/// control does not take that text as a comment.
pub(crate) fn with_open_comment(text: &str) -> Cow<'_, str> {
    match open_comment(text) {
        Some((before, after)) => format!("{before} {}", after.replace(['(', ';'], " ")).into(),
        None => text.into(),
    }
}

/// Whether a line of the main program ends it (LinuxCNC Documentation 2.9.7, pp. 908, 921 and 991).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ends {
    Yes,
    /// An M word with an expression, or an M99: the end of a numbered program, or a jump to line 1.
    Maybe,
}

/// Looks for an M2 or M30 in a squeezed line. Assignments can stand before and after the words of a
/// line; an M in brackets or in the name of a parameter is not a word.
pub(crate) fn ends(text: &str) -> Option<Ends> {
    let (mut depth, mut last, mut found) = (0i32, ' ', None);
    for (i, c) in text.char_indices() {
        depth += i32::from(matches!(c, '[' | '<')) - i32::from(matches!(c, ']' | '>'));
        let word = c == 'M' && depth == 0 && !last.is_ascii_alphabetic();
        last = c;
        if !word {
            continue;
        }
        let rest = &text[i + 1..];
        let digits = rest.find(|c: char| !matches!(c, '0'..='9' | '.' | '+' | '-'));
        let number = rest[..digits.unwrap_or(rest.len())].parse::<f64>();
        match number.map(|n| (n * 10.0).round() as i64) {
            Ok(20 | 300) => return Some(Ends::Yes),
            Ok(990) => found = Some(Ends::Maybe),
            Err(_) if rest.trim_start_matches(['+', '-']).starts_with(['#', '[']) => {
                found = Some(Ends::Maybe);
            }
            _ => {}
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_open_comment_is_found() {
        assert_eq!(open_comment("G0 X1 (a Y5"), Some(("G0 X1 ", "a Y5")));
        assert_eq!(
            open_comment("(a) G0 (b (c ; d"),
            Some(("(a) G0 ", "b (c ; d"))
        );
        for closed in ["G0 X1", "(a (b) Y5)", "G0 (a;b) X1", "G0 X1 ; (a"] {
            assert_eq!(open_comment(closed), None, "{closed}");
        }
        assert_eq!(with_open_comment("(a;(G68"), " a  G68");
    }

    #[test]
    fn a_semicolon_ends_a_block_or_starts_a_comment() {
        let text = "G0 X1; Y5 (a;b) ;\n%;\nG1";
        let got = |ends| -> Vec<(usize, usize)> {
            let blocks = read(text, ends);
            let held = blocks.iter().filter(|b| !b.words.is_empty());
            held.map(|b| (b.line, b.words.len())).collect()
        };
        assert_eq!(got(true), [(1, 2), (1, 1), (3, 1)]);
        assert_eq!(got(false), [(1, 2), (3, 1)]);
        assert!(read(text, true).iter().any(|b| b.is_percent));
    }
}
