//! The local names of the main program or of one subroutine, and which of its lines the control can
//! come to: not the ones below a `return`, `break`, `continue`, M2 or M30 of the same branch. Flow
//! from the cited facts of each control; our own code (CamCraftLabs#663).

use std::collections::HashSet;

use crate::o_words::OKey;

/// A read of a local name that has no value.
pub(super) struct Unset {
    pub line: usize,
    pub name: String,
    /// The line sets the name to the left of the read.
    pub set_in_line: bool,
    /// The subroutine, if it is in one.
    pub sub: Option<String>,
}

/// A branch or loop that is open.
struct Open {
    label: String,
    /// `If`, `Do`, `While` or `Repeat`.
    key: OKey,
    /// Of an `if`: it has an `else`, and the control can come to the end of one of its branches.
    has_else: bool,
    live: bool,
    /// A line that the control can come to leaves it, or starts the next pass of the loop.
    broken: bool,
    continued: bool,
}

#[derive(Default)]
pub(super) struct Scope {
    set: HashSet<String>,
    tested: HashSet<String>,
    /// Reads of a name with no value.
    unset: Vec<Unset>,
    /// The same inside a loop: a line further down in it may set the name before its next pass.
    in_loop: Vec<Unset>,
    open: Vec<Open>,
    /// How many of the open ones are loops.
    loops: usize,
    /// The control does not come to the lines from here to the end of this many open blocks (or to
    /// the next branch of the last of them).
    dead: Option<usize>,
    /// A `return` that the control can come to.
    returned: bool,
    /// From here on it is not certain which lines run: none of them is read.
    stopped: bool,
}

impl Scope {
    /// Whether the control can come to the line.
    pub fn runs(&self) -> bool {
        self.dead.is_none() && !self.stopped
    }

    pub fn stopped(&self) -> bool {
        self.stopped
    }

    /// Reads no more lines. A name of an open loop is not certain: a line that is not read can set it
    /// for the next pass.
    pub fn stop(&mut self) {
        self.stopped = true;
        self.in_loop.clear();
    }

    /// Whether a call of this subroutine can come back, at its `endsub`.
    pub fn comes_back(&self) -> bool {
        self.returned || self.runs()
    }

    /// How many branches and loops are open.
    pub fn depth(&self) -> usize {
        self.open.len()
    }

    /// The control does not come to the lines below in this branch.
    pub fn leave(&mut self) {
        self.dead.get_or_insert(self.open.len());
    }

    pub fn read(&mut self, line: usize, name: &str, set_in_line: bool) {
        if self.set.contains(name) {
            return;
        }
        let list = if self.loops == 0 {
            &mut self.unset
        } else {
            &mut self.in_loop
        };
        list.push(Unset {
            line,
            name: name.to_string(),
            set_in_line,
            sub: None,
        });
    }

    pub fn test(&mut self, name: &str) {
        self.tested.insert(name.to_string());
    }

    pub fn give(&mut self, names: HashSet<&str>) {
        self.set.extend(names.into_iter().map(String::from));
    }

    fn find(&self, label: &str, keys: &[OKey]) -> Option<usize> {
        self.open
            .iter()
            .rposition(|o| o.label == label && keys.contains(&o.key))
    }

    /// Whether the lines that do not run started inside the open block `i`.
    fn dead_inside(&self, i: usize) -> bool {
        self.dead.is_some_and(|d| d > i)
    }

    /// Follows an O-word before the reads of its line: the next branch of an `if`, and the condition
    /// at the end of a `do`, run also when the line above does not go on to them.
    pub fn arrive(&mut self, label: &str, key: OKey) {
        let run = match key {
            OKey::ElseIf | OKey::Else => {
                let Some(i) = self.find(label, &[OKey::If]) else {
                    return;
                };
                let live = self.runs();
                self.open[i].live |= live;
                self.open[i].has_else |= key == OKey::Else;
                self.dead_inside(i)
            }
            OKey::While => {
                let i = self.find(label, &[OKey::Do]);
                i.is_some_and(|i| self.open[i].continued && self.dead_inside(i))
            }
            _ => false,
        };
        if run {
            self.dead = None;
        }
    }

    /// Follows the branches and loops of an O-word, after the reads of its line.
    pub fn nest(&mut self, label: &str, key: OKey, in_sub: bool) {
        match key {
            OKey::While if self.find(label, &[OKey::Do]).is_some() => self.close(label, OKey::Do),
            OKey::If | OKey::Do | OKey::While | OKey::Repeat => {
                self.loops += usize::from(key != OKey::If);
                self.open.push(Open {
                    label: label.to_string(),
                    key,
                    has_else: false,
                    live: false,
                    broken: false,
                    continued: false,
                });
            }
            OKey::EndIf => self.close(label, OKey::If),
            OKey::EndWhile => self.close(label, OKey::While),
            OKey::EndRepeat => self.close(label, OKey::Repeat),
            OKey::Return if in_sub && self.runs() => {
                self.returned = true;
                self.leave();
            }
            OKey::Break | OKey::Continue if self.runs() => {
                // Tormach's page lets a break leave an `if` too.
                let keys = [OKey::Do, OKey::While, OKey::If];
                let keys = &keys[..if key == OKey::Break { 3 } else { 2 }];
                if let Some(i) = self.find(label, keys) {
                    self.open[i].broken |= key == OKey::Break;
                    self.open[i].continued |= key == OKey::Continue;
                    self.leave();
                }
            }
            _ => {}
        }
    }

    fn close(&mut self, label: &str, key: OKey) {
        let Some(i) = self.find(label, &[key]) else {
            return;
        };
        let inside = self.dead_inside(i);
        let o = self.open.remove(i);
        if inside {
            // The control comes to the line below by another way, or not at all.
            let other_way = match key {
                OKey::If => o.live || !o.has_else || o.broken,
                OKey::Do => o.broken,
                _ => true,
            };
            self.dead = (!other_way).then_some(i);
        }
        if key != OKey::If {
            self.loops -= 1;
            self.end_loops();
        }
    }

    /// Below the last open loop, a name that no line of the loop sets has no value.
    fn end_loops(&mut self) {
        if self.loops == 0 {
            let set = &self.set;
            let left = self.in_loop.drain(..).filter(|u| !set.contains(&u.name));
            self.unset.extend(left);
        }
    }

    /// The first read of each name that has no value. A name that EXISTS asks for is not one: the
    /// program knows that it can be missing.
    pub fn finish(mut self) -> Vec<Unset> {
        self.loops = 0;
        self.end_loops();
        let mut seen = self.tested;
        self.unset.sort_by_key(|u| u.line);
        self.unset.retain(|u| seen.insert(u.name.clone()));
        self.unset
    }
}
