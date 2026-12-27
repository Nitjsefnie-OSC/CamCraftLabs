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
/// down. Each pass finds one more step of such a chain. The page of LinuxCNC allows 10 calls inside each other
/// (Documentation 2.9.7, p. 990); a program that needs more passes than these is not checked.
const MAX_PASSES: usize = 12;

/// What the walk of a program found.
#[derive(Default)]
pub(super) struct Found {
    /// Each use in a line that the program can come to.
    pub uses: Vec<(usize, Use)>,
    pub unset: Vec<Unset>,
    /// The line from which the parameters are not read.
    pub stop: Option<usize>,
    known: Known,
}

/// What a pass found about the calls of subroutines, for the next pass.
#[derive(Default, PartialEq)]
struct Known {
    /// The subroutines that end the program: their calls do not come back.
    last: HashSet<String>,
    /// The ones that the walk did not read to their end: it is not certain that their calls come
    /// back.
    unsure: HashSet<String>,
}

/// `cut`: the O-words are not read to the end of the file.
pub(super) fn walk(blocks: &[Block], words: &[o_words::Word], cut: bool) -> Found {
    let with = |key: OKey| words.iter().filter(move |w| w.2 == key).map(|w| &w.1);
    let defined: HashSet<&String> = with(OKey::Sub).collect();
    // The definitions of these can be in the part that is not read.
    let missing = with(OKey::Call).filter(|l| cut && !defined.contains(l));
    let missing: HashSet<String> = missing.cloned().collect();
    let pass = |known: &Known| {
        let mut found = pass(blocks, words, known);
        found.known.unsure.extend(missing.iter().cloned());
        found
    };
    let mut known = Known {
        unsure: missing.clone(),
        ..Known::default()
    };
    let mut found = pass(&known);
    for _ in 1..MAX_PASSES {
        if found.known == known {
            break;
        }
        known = found.known;
        found = pass(&known);
    }
    if found.known != known {
        // It is not certain which calls come back, so no line is certain to run.
        return Found {
            stop: Some(0),
            ..Found::default()
        };
    }
    found
}

/// An O-word that the reader of O-words left out: its label or its keyword is not certain.
fn not_certain(b: &Block, text: &str) -> bool {
    let word = text.strip_prefix('O').filter(|_| b.is_macro);
    let key = word.and_then(o_key).map(|(_, key)| key);
    key.is_some_and(|k| k.len() > 1 && k != "CALL")
}

/// One walk, with what the pass before it found about the calls.
fn pass(blocks: &[Block], words: &[o_words::Word], known: &Known) -> Found {
    let at: HashMap<usize, (&str, OKey)> =
        words.iter().map(|w| (w.0, (w.1.as_str(), w.2))).collect();
    let mut found = Found::default();
    let mut used: Vec<(Option<&str>, usize, Use)> = Vec::new();
    // The line of the first call that is not certain to come back.
    let mut doubt: Option<usize> = None;
    // The line of the last endsub.
    let mut ended = 0;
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
            let uses = use_line(scope, b.line, &text);
            used.extend(uses.into_iter().map(|u| (name, b.line, u)));
            match word {
                Some((label, OKey::Call)) => {
                    calls.entry(name).or_default().push(label);
                    if known.unsure.contains(label) {
                        scope.stop();
                        doubt.get_or_insert(b.line + 1);
                    } else if known.last.contains(label) {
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
        } else if scope.stopped() {
            tests(scope, &text);
        }
        match word {
            Some((_, OKey::EndSub)) => {
                ended = b.line;
                if let Some((label, scope)) = sub.take() {
                    if scope.comes_back() {
                        comes_back.insert(label);
                    } else if scope.stopped() {
                        found.known.unsure.insert(label.to_string());
                    } else {
                        found.known.last.insert(label.to_string());
                    }
                    found.unset.extend(unset_in(label, scope));
                }
            }
            Some((label, key)) => scope.nest(label, key, name.is_some()),
            None => {}
        }
    }
    if let Some(stop) = found.stop {
        // A line below can set a name for the next pass of a loop that is open here, or ask for it.
        let mut open = sub.take();
        for scope in open.iter_mut().map(|s| &mut s.1).chain([&mut main]) {
            scope.stop();
            let below = blocks.iter().filter(|b| b.line >= stop);
            below.for_each(|b| tests(scope, &squeeze(&b.text)));
        }
        if let Some((label, scope)) = open {
            found.unset.extend(unset_in(label, scope));
        }
        let subs = words.iter().filter(|w| w.2 == OKey::Sub && w.0 > ended);
        found.known.unsure.extend(subs.map(|w| w.1.clone()));
    }
    found.stop = found.stop.into_iter().chain(doubt).min();
    // With two definitions of one label, it is not certain which one a call runs.
    let one_way = |l: &String| !comes_back.contains(l.as_str());
    found.known.last.retain(one_way);
    found.known.unsure.retain(one_way);
    // A subroutine that nothing here calls can get its names from somewhere else: a remapped code
    // sets them for it.
    let called = called(&calls);
    let runs = |u: &Unset| u.sub.as_deref().is_some_and(|s| called.contains(s));
    found.unset.retain(runs);
    found.unset.extend(main.finish());
    let used = used.into_iter();
    let used = used.filter(|(sub, ..)| sub.is_none_or(|s| called.contains(s)));
    found.uses = used.map(|(_, line, u)| (line, u)).collect();
    found
}

/// The reads of a subroutine that have no value.
fn unset_in(label: &str, scope: Scope) -> impl Iterator<Item = Unset> {
    let sub = Some(label.to_string());
    let unset = scope.finish().into_iter();
    unset.map(move |u| Unset {
        sub: sub.clone(),
        ..u
    })
}

/// Takes the names that a line asks for with EXISTS, when it is not certain that it runs.
fn tests(scope: &mut Scope, text: &str) {
    for u in uses(text) {
        if let Use::Test(n) = u {
            scope.test(&n);
        }
    }
}

/// Takes the uses of a line that runs.
fn use_line(scope: &mut Scope, line: usize, text: &str) -> Vec<Use> {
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
    uses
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
