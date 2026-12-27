//! Shared by the build scripts of the machinability and mold crates (CamCraftLabs#1435): packs the
//! texts that locales.rs or keyed_locales.rs read, one deflate stream (RFC 1951) for each language.
//! `findings::packed` unpacks a language when its first text is read. The plugins' modules hold
//! these texts in every language, and SolidCraft takes a module of at most 16 MiB.
//! Provenance: our own code; miniz_oxide does the packing.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt::Write as _;
use std::path::Path;

/// `pub const OTHERS`: each language as `(tag, a function that unpacks its texts once)`. `IDS` holds
/// the ids of all languages once; a stream holds the texts in that order, with a zero byte between
/// them and nothing for an id that the language does not have. The streams go to files in `out`.
pub fn tables(
    languages: &[(String, BTreeMap<String, String>)],
    out: &Path,
) -> Result<String, Box<dyn Error>> {
    let ids: BTreeSet<&String> = languages.iter().flat_map(|(_, t)| t.keys()).collect();
    let mut code = format!("static IDS: [&str; {}] = [\n", ids.len());
    for id in &ids {
        writeln!(code, "    {id:?},")?;
    }
    writeln!(code, "];")?;
    let mut list = String::from("pub const OTHERS: &[(&str, findings::catalog::Texts)] = &[\n");
    for (n, (tag, texts)) in languages.iter().enumerate() {
        if let Some((id, _)) = texts.iter().find(|(_, text)| text.contains('\0')) {
            return Err(format!("{tag}: `{id}` has a zero byte").into());
        }
        let all: Vec<&str> = ids
            .iter()
            .map(|id| texts.get(*id).map_or("", String::as_str))
            .collect();
        let all = all.join("\0");
        let file = format!("{tag}.deflate");
        std::fs::write(
            out.join(&file),
            miniz_oxide::deflate::compress_to_vec(all.as_bytes(), 9),
        )?;
        writeln!(code, "fn unpack_{n}() -> findings::catalog::Entries {{")?;
        writeln!(
            code,
            "    static OPEN: std::sync::OnceLock<findings::catalog::Entries> = \
             std::sync::OnceLock::new();"
        )?;
        writeln!(
            code,
            "    OPEN.get_or_init(|| findings::packed::unpack(&IDS, {}, \
             include_bytes!(concat!(env!(\"OUT_DIR\"), \"/{file}\"))))\n}}",
            all.len()
        )?;
        writeln!(
            list,
            "    ({tag:?}, findings::catalog::Texts::Packed(unpack_{n})),"
        )?;
    }
    writeln!(code, "{list}];")?;
    Ok(code)
}
