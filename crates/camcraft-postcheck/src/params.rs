//! Numbered and named parameters (`#5`, `#<name>`): a local name that is read before the program
//! gives it a value, a value given to a read-only name, a number that the control does not have, and
//! the argument of EXISTS. Scopes and names from the cited facts of each control; our own code
//! (CamCraftLabs#663).

use std::collections::HashSet;

use camcraft_ncfacts::FactSet;
use camcraft_nclint::token::Block;
use serde::{Deserialize, Serialize};

use crate::binding::Rule;
use crate::flow::{o_key, squeeze};
use crate::o_words;
use crate::run::Ctx;

mod read;
mod scope;
mod walk;

use read::{Param, Use, uses};
use scope::Unset;
use walk::walk;

/// What a rule reports.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum ParamForm {
    /// A local name is read, and no line before it in its subroutine or main program sets it.
    NotSet,
    /// The same, but the line gives it a value to the left of the read: the control reads the value
    /// from before the line, and there is none.
    NotSetBefore,
    /// The program gives a value to one of these names (lower case, with no `#<` and `>`).
    ReadOnly { names: Vec<String> },
    /// The program gives a value to an entry of the INI file (`#<_ini[section]name>`).
    IniSet,
    /// EXISTS has a numbered parameter as its argument.
    ExistsNumber,
    /// EXISTS has another argument than one parameter.
    ExistsArgument,
    /// The number of a parameter is outside these limits.
    Number { min: u64, max: u64 },
}

impl ParamForm {
    /// The names of a read-only rule that no fact of the control calls read-only.
    pub(crate) fn not_read_only<'a>(&'a self, control: &str, facts: &FactSet) -> Vec<&'a str> {
        let Self::ReadOnly { names } = self else {
            return Vec::new();
        };
        let known = |name: &str| {
            facts.iter().any(|f| {
                f.control == control && f.object.contains("read-only") && covers(&f.subject, name)
            })
        };
        let unknown = names.iter().filter(|n| !known(n));
        unknown.map(String::as_str).collect()
    }
}

/// Whether the subject of a fact is this name (`#<_x>`), or a range of axes with it
/// (`#<_y>-#<_w>`).
fn covers(subject: &str, name: &str) -> bool {
    const AXES: &str = "xyzabcuvw";
    let inner = subject.strip_prefix("#<");
    let Some(names) = inner.and_then(|s| s.strip_suffix('>')) else {
        return false;
    };
    let Some((from, to)) = names.split_once(">-#<") else {
        return names == name;
    };
    let axis = |s: &str| {
        let last = s.chars().last()?;
        Some((s.strip_suffix(last)?.to_string(), AXES.find(last)?))
    };
    match (axis(from), axis(to), axis(name)) {
        (Some(a), Some(b), Some(n)) => a.0 == n.0 && b.0 == n.0 && (a.1..=b.1).contains(&n.1),
        _ => false,
    }
}

/// The first line from `from` on that uses a parameter and is not one of `read`.
fn first_use(blocks: &[Block], from: usize, read: &[(usize, Use)]) -> Option<usize> {
    let read: HashSet<usize> = read.iter().map(|(line, _)| *line).collect();
    let below = blocks.iter().filter(|b| b.line >= from);
    let below = below.filter(|b| !read.contains(&b.line));
    below
        .filter(|b| !uses(&squeeze(&b.text)).is_empty())
        .map(|b| b.line)
        .next()
}

/// The first line from `from` on with a parameter that is not checked. When there is none, but a
/// line above has one, it is the first call: it can run a subroutine from above.
fn first_not_read(blocks: &[Block], from: usize, read: &[(usize, Use)]) -> Option<usize> {
    first_use(blocks, 0, read)?;
    let call = |b: &&Block| {
        let text = squeeze(&b.text);
        let word = text.strip_prefix('O').filter(|_| b.is_macro);
        word.and_then(o_key)
            .is_some_and(|(_, key)| key.eq_ignore_ascii_case("call"))
    };
    let mut below = blocks.iter().filter(|b| b.line >= from);
    first_use(blocks, from, read).or_else(|| below.find(call).map(|b| b.line))
}

/// Checks the parameters of a program. A fault with no rule of the control is not reported.
pub(crate) fn check(cx: &mut Ctx<'_>, blocks: &[Block]) {
    let rules = cx.rules().filter_map(|(r, _)| match r {
        Rule::Parameters { form, .. } => Some((r, form)),
        _ => None,
    });
    let rules: Vec<_> = rules.collect();
    if rules.is_empty() || first_use(blocks, 0, &[]).is_none() {
        return;
    }
    let mut found = match o_words::read(blocks) {
        Ok((words, end)) => walk(blocks, &words, end.is_some()),
        Err(line) => {
            let why = "parameters of the program not checked: this O-word cannot be followed";
            cx.report.skip(line, why);
            return;
        }
    };
    if let Some(line) = found
        .stop
        .and_then(|l| first_not_read(blocks, l, &found.uses))
    {
        let why = "parameters not checked from this line: it is not certain that it runs";
        cx.report.skip(line, why);
    }
    // No fact says which local names a subprogram of M98 sees.
    let m98 = blocks.iter().find(|b| squeeze(&b.text).contains("M98"));
    if let Some(b) = m98.filter(|_| !found.unset.is_empty()) {
        found.unset.clear();
        let why = "names that are read before they have a value not checked: M98 in the program";
        cx.report.skip(b.line, why);
    }
    for (rule, form) in rules {
        for u in &found.unset {
            if let Some(msg) = no_value(form, u) {
                cx.emit(rule, "parameters", u.line, msg);
            }
        }
        for (line, used) in &found.uses {
            if let Some(msg) = fault(form, used) {
                cx.emit(rule, "parameters", *line, msg);
            }
        }
    }
}

/// The fault of a read of a name with no value, if it is the one that the rule reports.
fn no_value(form: &ParamForm, u: &Unset) -> Option<String> {
    let name = &u.name;
    match form {
        ParamForm::NotSetBefore if u.set_in_line => Some(format!(
            "#<{name}> has no value before this line, which reads it before it gives the new value"
        )),
        ParamForm::NotSet if !u.set_in_line => {
            let place = match &u.sub {
                Some(o) => format!("in o{o}, which does not see the names of its caller"),
                None => "in the main program".to_string(),
            };
            Some(format!(
                "#<{name}> has no value: no line above sets it {place}"
            ))
        }
        _ => None,
    }
}

/// The fault of one use by itself, if it is the one that the rule reports.
fn fault(form: &ParamForm, used: &Use) -> Option<String> {
    match (form, used) {
        (ParamForm::ReadOnly { names }, Use::Set(Param::Name(n))) if names.contains(n) => Some(
            format!("#<{n}> is read-only: a program cannot give it a value"),
        ),
        (ParamForm::IniSet, Use::Set(Param::Name(n))) if n.starts_with("_ini[") => Some(format!(
            "#<{n}> is an entry of the INI file: a program cannot give it a value"
        )),
        (ParamForm::ExistsNumber, Use::TestNumber) | (ParamForm::ExistsArgument, Use::BadTest) => {
            Some("EXISTS takes one named parameter: EXISTS[#<name>]".to_string())
        }
        (
            ParamForm::Number { min, max },
            Use::Read(Param::Number(n)) | Use::Set(Param::Number(n)),
        ) if n < min || n > max => Some(format!(
            "this parameter number is not in the control: they go from {min} to {max}"
        )),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
