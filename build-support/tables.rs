//! Shared by the build scripts of the plugins (CamCraftLabs#1435): makes the plain tables of
//! `findings::catalog` from the texts that locales.rs or keyed_locales.rs read. The texts that a
//! panel's `describe` and the `design.changed` listener read stay plain: both run on a small fixed
//! fuel (CamCraftLabs#384, #566), and packed.rs would unpack a whole language in it.
//! Provenance: our own code.

use std::collections::BTreeMap;
use std::fmt::{Error, Write as _};

/// `pub const OTHERS`: each language as `(tag, texts sorted by id)`. The texts are statics: a
/// constant would be compiled in again at each place that uses it.
pub fn tables(languages: &[(String, BTreeMap<String, String>)]) -> Result<String, Error> {
    let mut out = String::new();
    let mut list = String::from("pub const OTHERS: &[(&str, findings::catalog::Texts)] = &[\n");
    for (n, (tag, texts)) in languages.iter().enumerate() {
        writeln!(
            list,
            "    ({tag:?}, findings::catalog::Texts::Plain(&T{n})),"
        )?;
        writeln!(out, "static T{n}: [(&str, &str); {}] = [", texts.len())?;
        for (id, text) in texts {
            writeln!(out, "    ({id:?}, {text:?}),")?;
        }
        writeln!(out, "];")?;
    }
    writeln!(out, "{list}];")?;
    Ok(out)
}
