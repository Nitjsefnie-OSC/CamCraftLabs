//! The translated texts are packed when the crate is compiled (CamCraftLabs#1435): what a reader gets
//! is each file of locales/<tag>/, text for text. Provenance: our own tests.

use machinability::text::CATALOGS;
use std::collections::BTreeMap;
use std::path::Path;

#[test]
fn every_unpacked_text_is_the_text_of_its_file() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("locales");
    let mut files: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    for folder in std::fs::read_dir(dir).expect("locales").flatten() {
        let tag = folder.file_name().to_string_lossy().to_ascii_lowercase();
        let texts = files.entry(tag).or_default();
        for path in std::fs::read_dir(folder.path()).expect("folder").flatten() {
            let json = std::fs::read_to_string(path.path()).expect("file");
            let file: BTreeMap<String, String> = serde_json::from_str(&json).expect("texts");
            texts.extend(file.into_iter().filter(|(id, _)| !id.starts_with('_')));
        }
    }
    let served: BTreeMap<String, BTreeMap<String, String>> = CATALOGS
        .languages()
        .map(|(tag, texts)| {
            let texts = texts.iter().map(|(id, t)| (id.to_string(), t.to_string()));
            (tag.to_string(), texts.collect())
        })
        .collect();
    assert!(files.len() >= 10, "{}", files.len());
    assert!(served.keys().eq(files.keys()));
    for (tag, texts) in &files {
        assert!(texts.len() > 1500, "{tag}: {}", texts.len());
        assert!(
            served[tag] == *texts,
            "{tag}: a text is not that of its file"
        );
    }
}
