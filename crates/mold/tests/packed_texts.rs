//! The translated texts are packed when the crate is compiled (CamCraftLabs#1435): what a reader gets
//! is each file of locales/, text for text. Provenance: our own tests.

use mold::catalog::CATALOGS;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

#[test]
fn every_unpacked_text_is_the_text_of_its_file() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("locales");
    let mut files = BTreeMap::new();
    for path in std::fs::read_dir(dir).expect("locales").flatten() {
        let path = path.path();
        let tag = path.file_stem().expect("name").to_string_lossy();
        let json = std::fs::read_to_string(&path).expect("file");
        let mut texts: BTreeMap<String, Value> = serde_json::from_str(&json).expect("an object");
        texts.retain(|id, _| !id.starts_with('_'));
        let texts: Vec<(String, String)> = texts
            .into_iter()
            .map(|(id, entry)| (id, entry["text"].as_str().expect("a text").to_string()))
            .collect();
        files.insert(tag.to_ascii_lowercase(), texts);
    }
    let served: BTreeMap<String, Vec<(String, String)>> = CATALOGS
        .languages()
        .map(|(tag, texts)| {
            let texts = texts.iter().map(|(id, t)| (id.to_string(), t.to_string()));
            (tag.to_string(), texts.collect())
        })
        .collect();
    assert!(files.len() >= 10, "{}", files.len());
    assert!(served.keys().eq(files.keys()));
    for (tag, texts) in &files {
        assert!(texts.len() > 1900, "{tag}: {}", texts.len());
        assert!(
            served[tag] == *texts,
            "{tag}: a text is not that of its file"
        );
    }
}

/// The table is unpacked once and kept: every text of it can be handed out as `'static`.
#[test]
fn a_language_is_unpacked_once() {
    let tables = || CATALOGS.languages().map(|(_, texts)| texts.as_ptr());
    assert!(tables().eq(tables()));
}
