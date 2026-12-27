//! Walks a program in the order of its lines and finds the parameters that it uses in the lines that
//! the control can come to, and the subroutines that it calls. Flow from the cited facts of each
//! control; our own code (CamCraftLabs#663).

use std::collections::{HashMap, HashSet};

use camcraft_nclint::token::Block;

use super::read::{Param, Use, uses};
use super::scope::{Scope, Unset};
use crate::blocks::{Ends, ends};
use crate::flow::{o_key, squeeze};
use crate::o_words::{self, OKey};

/// More open blocks than any program has: the rest is not read, so that each step stays short.
const MAX_OPEN: usize = 1000;

/// A subroutine can end the program for the lines below its call, also through a subroutine further
/// down. Each pass finds one more step of such a chain; a longer chain counts as one that comes back.
const MAX_PASSES: usize = 8;

/// What the walk of a program found.
#[derive(Default)]
pub(super) struct Found {
    /// Each use in a line that the program can come to.
    pub uses: Vec<(usize, Use)>,
    pub unset: Vec<Unset>,
    /// The line from which the parameters are not read.
    pub stop: Option<usize>,
    /// The subroutines that end the program: their calls do not come back.
    last: HashSet<String>,
}

pub(super) fn walk(blocks: &[Block], words: &[o_words::Word]) -> Found {
    let mut found = pass(blocks, words, &HashSet::new());
    let mut known = HashSet::new();
    for _ in 1..MAX_PASSES {
        if found.last == known {
            break;
        }
        known = found.last;
        found = pass(blocks, words, &known);
    }
    found
}

/// An O-word that the reader of O-words left out: its label or its keyword is not certain.
fn not_certain(b: &Block, text: &str) -> bool {
    let word = text.strip_prefix('O').filter(|_| b.is_macro);
    let key = word.and_then(o_key).map(|(_, key)| key);
    key.is_some_and(|k| k.len() > 1 && k != "CALL")
}

/// One walk. A call of a subroutine of `last` ends the program.
fn pass(blocks: &[Block], words: &[o_words::Word], last: &HashSet<String>) -> Found {
    let at: HashMap<usize, (&str, OKey)> =
        words.iter().map(|w| (w.0, (w.1.as_str(), w.2))).collect();
    let mut found = Found::default();
    // Who calls whom, in lines that run. The main program has no name.
    let mut calls: HashMap<Option<&str>, Vec<&str>> = HashMap::new();
    let mut comes_back: HashSet<&str> = HashSet::new();
    let mut main = Scope::default();
    let mut sub: Option<(&str, Scope)> = None;
    let mut seen = false;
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
            sub = Some((label, Scope::default()));
            continue;
        }
        let name = sub.as_ref().map(|s| s.0);
        let scope = sub.as_mut().map_or(&mut main, |s| &mut s.1);
        let text = squeeze(&b.text);
        let lost = name.is_some() && word.is_none() && not_certain(b, &text);
        if lost || scope.depth() >= MAX_OPEN {
            found.stop = Some(b.line);
            break;
        }
        if let Some((label, key)) = word {
            scope.arrive(label, key);
        }
        if scope.runs() {
            use_line(scope, b.line, &text, &mut found.uses);
            match word {
                Some((label, OKey::Call)) => {
                    calls.entry(name).or_default().push(label);
                    if last.contains(label) {
                        scope.leave();
                    }
                }
                Some(_) => {}
                None => match ends(&text) {
                    Some(Ends::Yes) => scope.leave(),
                    Some(Ends::Maybe) => {
                        found.stop = Some(b.line + 1);
                        break;
                    }
                    None => {}
                },
            }
        }
        match word {
            Some((_, OKey::EndSub)) => {
                if let Some((label, scope)) = sub.take() {
                    if scope.comes_back() {
                        comes_back.insert(label);
                    } else {
                        found.last.insert(label.to_string());
                    }
                    let unset = scope.finish().into_iter().map(|u| Unset {
                        sub: Some(label.to_string()),
                        ..u
                    });
                    found.unset.extend(unset);
                }
            }
            Some((label, key)) => scope.nest(label, key, name.is_some()),
            None => {}
        }
    }
    // With two definitions of one label, it is not certain which one a call runs.
    found.last.retain(|l| !comes_back.contains(l.as_str()));
    // A subroutine that nothing here calls can get its names from somewhere else: a remapped code
    // sets them for it.
    let called = called(&calls);
    let runs = |u: &Unset| u.sub.as_deref().is_some_and(|s| called.contains(s));
    found.unset.retain(runs);
    found.unset.extend(main.finish());
    found
}

/// Takes the uses of a line that runs.
fn use_line(scope: &mut Scope, line: usize, text: &str, out: &mut Vec<(usize, Use)>) {
    let uses = uses(text);
    // The control reads all values of a line before it gives the new ones.
    let mut new: HashSet<&str> = HashSet::new();
    for u in &uses {
        match u {
            Use::Read(Param::Name(n)) if !n.starts_with('_') => {
                scope.read(line, n, new.contains(n.as_str()));
            }
            Use::Set(Param::Name(n)) => drop(new.insert(n)),
            Use::Test(n) => scope.test(n),
            _ => {}
        }
    }
    scope.give(new);
    out.extend(uses.into_iter().map(|u| (line, u)));
}

/// The subroutines that the main program calls, and the ones that these call.
fn called<'a>(calls: &HashMap<Option<&'a str>, Vec<&'a str>>) -> HashSet<&'a str> {
    let mut out: HashSet<&str> = HashSet::new();
    let mut next = vec![None];
    while let Some(caller) = next.pop() {
        for label in calls.get(&caller).into_iter().flatten() {
            if out.insert(label) {
                next.push(Some(*label));
            }
        }
    }
    out
}
