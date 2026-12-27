//! Reads the parameters of one line: which it reads, which it sets, and what it asks EXISTS for.
//! Form of a parameter from the cited facts of each control; our own code (CamCraftLabs#663).

/// A parameter as the program writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Param {
    Name(String),
    Number(u64),
}

/// One use of a parameter in a line.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Use {
    Read(Param),
    Set(Param),
    /// EXISTS with one name.
    Test(String),
    /// EXISTS with one number.
    TestNumber,
    /// EXISTS with anything else.
    BadTest,
}

/// The uses of parameters in a squeezed line, from left to right.
pub(super) fn uses(text: &str) -> Vec<Use> {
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
                _ => {
                    let len = arg.find(']').map_or(arg.len(), |i| i + 1);
                    let one = arg[..len]
                        .strip_prefix('#')
                        .and_then(|a| a.strip_suffix(']'));
                    let number = |d: &str| !d.is_empty() && d.bytes().all(|c| c.is_ascii_digit());
                    let used = if one.is_some_and(number) {
                        Use::TestNumber
                    } else {
                        Use::BadTest
                    };
                    (used, len)
                }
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
