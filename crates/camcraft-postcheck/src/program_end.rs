//! The end of a program: a code that ends it, or a closing percent line. A file that was cut off has
//! neither. Program format from RS-274/NGC (NIST IR 6556, sections 3.1 and 3.6.1) and the cited facts;
//! our own code (CamCraftLabs#663).

use camcraft_nclint::token::{Block, Code};
use serde::{Deserialize, Serialize};

use crate::binding::Rule;
use crate::flow::squeeze;
use crate::report::{Category, Cite};
use crate::run::Ctx;
use crate::state::m;

/// What must be at the end of a program.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum EndForm {
    /// Each program of the file has one of these codes. With `percent_pair`, a file between two
    /// percent lines needs none.
    Code {
        codes: Vec<String>,
        #[serde(default)]
        percent_pair: bool,
    },
    /// A file that starts with a percent line has a second one.
    ClosingPercent,
}

/// The codes that end a program on a control with no fact that asks for one: M2, M30, M99 and M199
/// (which takes the place of M30 on Haas).
const USUAL: [i64; 4] = [20, 300, 990, 1990];

const NO_END: &str = "the program stops here with no M2, M30 or M99";

/// A percent line, also with a program name or after a byte order mark.
fn is_mark(b: &Block) -> bool {
    b.is_percent || b.text.trim_start_matches('\u{feff}').starts_with('%')
}

/// A block with only a program number: a new program starts here.
fn is_number(b: &Block) -> bool {
    !b.is_macro
        && b.words.iter().any(|w| w.letter == 'O')
        && b.words.iter().all(|w| matches!(w.letter, 'O' | 'N'))
}

/// The block ends the program, or it may: an M word with an expression, or an end code in a line
/// that is not evaluated.
fn may_end(b: &Block, codes: &[Code]) -> bool {
    if b.codes('M').any(|c| codes.contains(&c)) {
        return true;
    }
    if !b.is_macro && b.format_issues.is_empty() {
        return false;
    }
    let text = squeeze(&b.text);
    let ends = |rest: &str| {
        let digits = rest.find(|c: char| !c.is_ascii_digit());
        let number = &rest[..digits.unwrap_or(rest.len())];
        rest.starts_with(['#', '['])
            || number
                .parse::<i64>()
                .is_ok_and(|n| codes.contains(&m(n.saturating_mul(10))))
    };
    text.split('M').skip(1).any(ends)
}

/// Nothing runs past this block, so it can be the last one: a jump, or the end of a subroutine
/// definition in a file of its own.
fn can_be_last(b: &Block) -> bool {
    let text = squeeze(&b.text);
    b.is_macro && (text.starts_with("GOTO") || text.starts_with('O') && text.contains("ENDSUB"))
}

/// The last line of each program of the file that has blocks and no end.
fn open_ends(blocks: &[Block], codes: &[Code]) -> Vec<usize> {
    let mut out = Vec::new();
    let mut last: Option<&Block> = None;
    let mut ended = false;
    let open = |last: Option<&Block>, ended: bool| {
        last.filter(|b| !ended && !can_be_last(b)).map(|b| b.line)
    };
    for b in blocks.iter().filter(|b| !is_mark(b)) {
        if is_number(b) {
            out.extend(open(last.take(), ended));
            ended = false;
        } else if b.is_macro || !b.words.is_empty() || !b.format_issues.is_empty() {
            last = Some(b);
            ended |= may_end(b, codes);
        }
    }
    out.extend(open(last, ended));
    out
}

/// Checks the end of each program of the file.
pub(crate) fn check(cx: &mut Ctx<'_>, blocks: &[Block]) {
    let held = || blocks.iter().filter(|b| !b.text.is_empty());
    let starts = held().next().is_some_and(is_mark);
    let paired = starts && held().filter(|b| is_mark(b)).count() > 1;
    let mut asked = false;
    let mut hits: Vec<(&Rule, usize, String)> = Vec::new();
    for (r, codes) in cx.rules() {
        let Rule::ProgramEnd { form, .. } = r else {
            continue;
        };
        match form {
            EndForm::Code { percent_pair, .. } => {
                asked = true;
                if *percent_pair && paired {
                    continue;
                }
                let pair = if *percent_pair {
                    ", and not between two % lines"
                } else {
                    ""
                };
                for line in open_ends(blocks, codes) {
                    hits.push((r, line, format!("{NO_END}{pair}: is the file complete?")));
                }
            }
            EndForm::ClosingPercent if starts && !paired => {
                let line = held().next_back().map_or(1, |b| b.line);
                let msg = "the file starts with a % line and has no second one: is it complete?";
                hits.push((r, line, msg.into()));
            }
            EndForm::ClosingPercent => {}
        }
    }
    for (r, line, msg) in hits {
        cx.emit(r, "program-end", line, msg);
    }
    if asked {
        return;
    }
    for line in open_ends(blocks, &USUAL.map(m)) {
        cx.emit_other(
            line,
            Category::ProgramEnd,
            "program-end",
            format!("{NO_END}: is the file complete?"),
            Cite::Own {
                reason: "a program that was cut off stops with the spindle on".into(),
            },
        );
    }
}
