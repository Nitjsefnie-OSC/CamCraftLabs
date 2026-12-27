//! Numbered and named parameters (`#5`, `#<name>`): a local name that is read before the program
//! gives it a value, a value given to a read-only name, a number that the control does not have, and
//! the argument of EXISTS. Scopes and names from the cited facts of each control; our own code
//! (CamCraftLabs#663).

use std::collections::{HashMap, HashSet};

use camcraft_ncfacts::FactSet;
use camcraft_nclint::token::Block;
use serde::{Deserialize, Serialize};

use crate::binding::Rule;
use crate::blocks::{Ends, ends};
use crate::flow::squeeze;
use crate::o_words::{self, OKey};
use crate::run::Ctx;

/// What a rule reports.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum ParamForm {
    /// A local name is read, and no line before it in its subroutine or main program sets it.
    NotSet,
    /// The program gives a value to one of these names (lower case, with no `#<` and `>`).
    ReadOnly { names: Vec<String> },
    /// The program gives a value to an entry of the INI file (`#<_ini[section]name>`).
    IniSet,
    /// EXISTS has another argument than one name.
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

/// A parameter as the program writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Param {
    Name(String),
    Number(u64),
}

/// One use of a parameter in a line.
#[derive(Debug, PartialEq, Eq)]
enum Use {
    Read(Param),
    Set(Param),
    /// EXISTS with one name.
    Test(String),
    /// EXISTS with anything else.
    BadTest,
}

/// The uses of parameters in a squeezed line, from left to right.
fn uses(text: &str) -> Vec<Use> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut at = 0;
    while let Some(c) = text[at..].chars().next() {
        if let Some(arg) = text[at..].strip_prefix("EXISTS[") {
            let name = arg.strip_prefix("#<").and_then(|a| a.split_once('>'));
            let (used, len) = match name {
                // Two characters before the name and two after it.
                Some((n, after)) if after.starts_with(']') => {
                    (Use::Test(n.to_ascii_lowercase()), n.len() + 4)
                }
                _ => (Use::BadTest, arg.find(']').map_or(arg.len(), |i| i + 1)),
            };
            out.push(used);
            at += "EXISTS[".len() + len;
            continue;
        }
        depth += i32::from(c == '[') - i32::from(c == ']');
        let indirect = text[..at].ends_with('#');
        at += c.len_utf8();
        if c != '#' {
            continue;
        }
        let body = &text[at..];
        let (param, len) = if let Some(name) = body.strip_prefix('<') {
            let Some((n, _)) = name.split_once('>') else {
                return out;
            };
            (Param::Name(n.to_ascii_lowercase()), n.len() + 2)
        } else {
            let end = body.find(|c: char| !c.is_ascii_digit());
            let digits = &body[..end.unwrap_or(body.len())];
            if digits.is_empty() {
                continue;
            }
            // A number with more digits than fit is above each limit.
            let number = digits.parse().unwrap_or(u64::MAX);
            (Param::Number(number), digits.len())
        };
        at += len;
        let set = depth == 0 && !indirect && text[at..].starts_with('=');
        out.push(if set {
            Use::Set(param)
        } else {
            Use::Read(param)
        });
    }
    out
}

/// The local names of the main program, or of one call of a subroutine.
#[derive(Default)]
struct Scope {
    set: HashSet<String>,
    tested: HashSet<String>,
    /// Reads of a name with no value, with their line.
    unset: Vec<(usize, String)>,
    /// The same inside a loop: a line further down in it may set the name before its next pass.
    in_loop: Vec<(usize, String)>,
    /// The open loops: their label, and whether it is a `do`.
    loops: Vec<(String, bool)>,
    branches: usize,
}

impl Scope {
    fn read(&mut self, line: usize, name: &str) {
        if self.set.contains(name) {
            return;
        }
        let list = if self.loops.is_empty() {
            &mut self.unset
        } else {
            &mut self.in_loop
        };
        list.push((line, name.to_string()));
    }

    fn close_loop(&mut self, label: &str) {
        if let Some(i) = self.loops.iter().rposition(|l| l.0 == label) {
            self.loops.remove(i);
        }
        if self.loops.is_empty() {
            let set = &self.set;
            let left = self.in_loop.drain(..).filter(|(_, n)| !set.contains(n));
            self.unset.extend(left);
        }
    }

    /// Follows the branches and loops of an O-word, after the reads of its line.
    fn nest(&mut self, label: &str, key: OKey) {
        let open_do = |l: &(String, bool)| l.1 && l.0 == label;
        match key {
            OKey::If => self.branches += 1,
            OKey::EndIf => self.branches = self.branches.saturating_sub(1),
            OKey::While if self.loops.iter().any(open_do) => self.close_loop(label),
            OKey::Do | OKey::While | OKey::Repeat => {
                self.loops.push((label.to_string(), key == OKey::Do));
            }
            OKey::EndWhile | OKey::EndRepeat => self.close_loop(label),
            _ => {}
        }
    }

    /// The first read of each name that has no value. A name that EXISTS asks for is not one: the
    /// program knows that it can be missing.
    fn finish(mut self) -> Vec<(usize, String)> {
        self.loops.clear();
        self.close_loop("");
        let mut seen = self.tested;
        self.unset.sort_by_key(|u| u.0);
        self.unset.retain(|(_, n)| seen.insert(n.clone()));
        self.unset
    }
}

/// What the walk of a program found.
#[derive(Default)]
struct Found {
    /// Each use in a line that the program can come to.
    uses: Vec<(usize, Use)>,
    /// Reads of a local name with no value: line, name, and the subroutine.
    unset: Vec<(usize, String, Option<String>)>,
    /// The line from which the parameters are not read.
    stop: Option<usize>,
}

fn walk(blocks: &[Block], words: &[o_words::Word]) -> Found {
    let at: HashMap<usize, (&str, OKey)> =
        words.iter().map(|w| (w.0, (w.1.as_str(), w.2))).collect();
    let calls = words.iter().filter(|w| w.2 == OKey::Call);
    let called: HashSet<&str> = calls.map(|w| w.1.as_str()).collect();
    let mut found = Found::default();
    let mut main = Scope::default();
    let mut sub: Option<(String, Scope)> = None;
    let (mut seen, mut ended) = (false, false);
    for b in blocks {
        if b.is_percent {
            if seen {
                break;
            }
            seen = true;
            continue;
        }
        seen |= b.is_macro || !b.words.is_empty();
        let word = at.get(&b.line).copied();
        if let Some((label, OKey::Sub)) = word {
            if sub.is_some() {
                found.stop = Some(b.line);
                break;
            }
            sub = Some((label.to_string(), Scope::default()));
            continue;
        }
        if ended && sub.is_none() {
            continue;
        }
        let text = squeeze(&b.text);
        let scope = sub.as_mut().map_or(&mut main, |s| &mut s.1);
        // The control reads all values of a line before it gives the new ones.
        let uses = uses(&text);
        for u in &uses {
            match u {
                Use::Read(Param::Name(n)) if !n.starts_with('_') => scope.read(b.line, n),
                Use::Test(n) => drop(scope.tested.insert(n.clone())),
                _ => {}
            }
        }
        for u in &uses {
            if let Use::Set(Param::Name(n)) = u {
                scope.set.insert(n.clone());
            }
        }
        found.uses.extend(uses.into_iter().map(|u| (b.line, u)));
        match word {
            Some((_, OKey::EndSub)) => {
                // A subroutine that nothing here calls can get its names from somewhere else: a
                // remapped code sets them for it.
                if let Some((label, scope)) = sub.take().filter(|s| called.contains(&*s.0)) {
                    let unset = scope.finish().into_iter();
                    let of_sub = unset.map(|(line, n)| (line, n, Some(label.clone())));
                    found.unset.extend(of_sub);
                }
            }
            Some((label, key)) => scope.nest(label, key),
            None if sub.is_none() && main.loops.is_empty() && main.branches == 0 => {
                match ends(&text) {
                    Some(Ends::Yes) => ended = true,
                    Some(Ends::Maybe) => {
                        found.stop = Some(b.line + 1);
                        break;
                    }
                    None => {}
                }
            }
            None => {}
        }
    }
    let of_main = main.finish().into_iter().map(|(line, n)| (line, n, None));
    found.unset.extend(of_main);
    found
}

/// The first line from `from` on that uses a parameter.
fn first_use(blocks: &[Block], from: usize) -> Option<usize> {
    let below = blocks.iter().filter(|b| b.line >= from);
    below
        .filter(|b| !uses(&squeeze(&b.text)).is_empty())
        .map(|b| b.line)
        .next()
}

/// Checks the parameters of a program. A fault with no rule of the control is not reported.
pub(crate) fn check(cx: &mut Ctx<'_>, blocks: &[Block]) {
    let rules = cx.rules().filter_map(|(r, _)| match r {
        Rule::Parameters { form, .. } => Some((r, form)),
        _ => None,
    });
    let rules: Vec<_> = rules.collect();
    if rules.is_empty() || first_use(blocks, 0).is_none() {
        return;
    }
    let mut found = match o_words::read(blocks) {
        Ok((words, _)) => walk(blocks, &words),
        Err(line) => {
            let why = "parameters of the program not checked: this O-word cannot be followed";
            cx.report.skip(line, why);
            return;
        }
    };
    if let Some(line) = found.stop.and_then(|l| first_use(blocks, l)) {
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
        if *form == ParamForm::NotSet {
            for (line, name, sub) in &found.unset {
                let place = match sub {
                    Some(o) => format!("in o{o}, which does not see the names of its caller"),
                    None => "in the main program".to_string(),
                };
                let msg = format!("#<{name}> has no value: no line above sets it {place}");
                cx.emit(rule, "parameters", *line, msg);
            }
            continue;
        }
        for (line, used) in &found.uses {
            if let Some(msg) = fault(form, used) {
                cx.emit(rule, "parameters", *line, msg);
            }
        }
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
        (ParamForm::ExistsArgument, Use::BadTest) => {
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
