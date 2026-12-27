//! The id of a finding's row: the finding's number and its faces, each body by its name. A number
//! in a list of bodies would name another body as soon as the reader's list is not the check's, as
//! when only one of them has the copies of a component (CamCraftLabs#1382).
//! Provenance: our own format.

use crate::text::tf;

/// The characters with a meaning in a row id, and the one that escapes them in a body's name.
const MARKS: [char; 4] = ['%', '|', ',', '.'];

/// The row id `<n>|<body>.<face>.<face>,<body>.<face>` of the finding `n` with `faces`: the name of
/// the body and the index in its `model.faces`. Each body is named once, because a panel may
/// repeat the id on hundreds of rows. The faces of one body stand together.
pub fn show(n: &str, faces: &[(String, usize)]) -> String {
    let mut bodies: Vec<(&str, String)> = Vec::new();
    for (body, face) in faces {
        let at = bodies.iter().position(|(b, _)| b == body);
        let at = at.unwrap_or_else(|| {
            bodies.push((body, escaped(body)));
            bodies.len() - 1
        });
        bodies[at].1.push_str(&format!(".{face}"));
    }
    let bodies: Vec<String> = bodies.into_iter().map(|(_, text)| text).collect();
    format!("{n}|{}", bodies.join(","))
}

/// The (body name, face index) pairs of a row id. A finding's second and later panel rows carry
/// `|<k>` after the faces, which names no more faces.
pub fn parse_row(row: &str) -> Result<Vec<(String, usize)>, String> {
    read(row).ok_or_else(|| tf("error.row", &[("row", &row)]))
}

fn read(row: &str) -> Option<Vec<(String, usize)>> {
    let mut parts = row.split('|');
    parts.next()?.parse::<usize>().ok()?;
    let bodies = parts.next()?;
    if let Some(k) = parts.next() {
        k.parse::<usize>().ok()?;
    }
    if parts.next().is_some() {
        return None;
    }
    let mut out = Vec::new();
    for group in bodies.split(',').filter(|_| !bodies.is_empty()) {
        let (body, faces) = group.split_once('.')?;
        let body = plain(body).filter(|b| !b.is_empty())?;
        for face in faces.split('.') {
            out.push((body.clone(), face.parse().ok()?));
        }
    }
    Some(out)
}

/// `name` with each of [`MARKS`] as `%` and its two hexadecimal digits.
fn escaped(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        if MARKS.contains(&c) {
            out.push_str(&format!("%{:02X}", u32::from(c)));
        } else {
            out.push(c);
        }
    }
    out
}

/// The name that [`escaped`] wrote.
fn plain(text: &str) -> Option<String> {
    let mut parts = text.split('%');
    let mut out = parts.next()?.to_string();
    for part in parts {
        let code = u32::from_str_radix(part.get(..2)?, 16).ok()?;
        out.push(char::from_u32(code).filter(|c| MARKS.contains(c))?);
        out.push_str(part.get(2..)?);
    }
    Some(out)
}
