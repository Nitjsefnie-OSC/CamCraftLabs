//! Shared by the build scripts of the crates with translated texts: reads the texts of
//! `locales/<tag>/*.json`, so that a new language adds files and no line to a shared list, and no
//! file is parsed at run time (CamCraftLabs#1106); tables.rs or packed.rs makes their tables.
//! Provenance: our own code; serde_json reads the files.

use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::error::Error;
use std::path::{Path, PathBuf};

/// The entries of the folder `dir`, by name in order, without hidden ones.
fn entries(dir: &Path) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let path = entry?.path();
        let hidden = path
            .file_name()
            .is_none_or(|n| n.to_string_lossy().starts_with('.'));
        if !hidden {
            out.push(path);
        }
    }
    out.sort();
    Ok(out)
}

/// The texts of one language: every `*.json` of its folder as one table. A name that starts with
/// `_` (`_note`, `_reviewed`) is about the file and is no text.
fn texts(dir: &Path) -> Result<BTreeMap<String, String>, Box<dyn Error>> {
    let mut out = BTreeMap::new();
    for path in entries(dir)? {
        let at = path.display();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            return Err(format!("{at}: not a .json file").into());
        }
        let json = std::fs::read_to_string(&path).map_err(|e| format!("{at}: {e}"))?;
        let map: Map<String, Value> =
            serde_json::from_str(&json).map_err(|e| format!("{at}: {e}"))?;
        for (id, text) in map.into_iter().filter(|(id, _)| !id.starts_with('_')) {
            let Value::String(text) = text else {
                return Err(format!("{at}: `{id}` is not a text").into());
            };
            if out.insert(id.clone(), text).is_some() {
                return Err(format!("{at}: `{id}` is in another file too").into());
            }
        }
    }
    Ok(out)
}

/// The texts by id of each language, with its tag in lower case.
type Languages = Vec<(String, BTreeMap<String, String>)>;

/// The texts of each language: a folder of `dir`.
pub fn read(dir: &Path) -> Result<Languages, Box<dyn Error>> {
    let mut out = Vec::new();
    for path in entries(dir)? {
        let tag = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        out.push((tag.to_ascii_lowercase(), texts(&path)?));
    }
    Ok(out)
}
