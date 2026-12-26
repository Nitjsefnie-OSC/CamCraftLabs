//! Temporary (CamCraftLabs#1431): the page of each stored part, before and after.
//! Provenance: our own test.
use machinability::worksheet::{Answers, make, words};
use machinability::{Settings, brep::Brep, reader, walls::OLD_1431};
use std::path::{Path, PathBuf};

fn parts(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).expect("dir").flatten() {
        let p = e.path();
        if p.is_dir() {
            parts(&p, out);
        } else if p.to_string_lossy().ends_with(".brep.json") {
            out.push(p);
        }
    }
}

fn page(b: &Brep, old: bool) -> String {
    OLD_1431.set(old);
    let s = make("part", b, &Settings::default(), &Answers::default());
    OLD_1431.set(false);
    s.map_or_else(
        |e| e,
        |x| format!("ready {}\n{}", x.ready, words::text(&x, false)),
    )
}

fn compare(files: &[PathBuf]) -> Vec<String> {
    let one = |p: &PathBuf| {
        let b = reader::load(&p.to_string_lossy()).ok()?;
        let (old, new) = (page(&b, true), page(&b, false));
        let less = |x: &str, y: &str, sign: &str| -> String {
            let gone = x.lines().filter(|l| !y.lines().any(|m| m == *l));
            gone.map(|l| format!("{sign} {l}\n")).collect()
        };
        let diff = less(&old, &new, "-") + &less(&new, &old, "+");
        let ready = u8::from(new.starts_with("ready true"));
        let small = u8::from(new.contains("1/8 in"));
        let name = p.file_name()?.to_string_lossy();
        Some(format!("{name} READY{ready} SMALL{small}\n{diff}"))
    };
    files.iter().filter_map(one).collect()
}

#[test]
fn zz_compare() {
    let mut files = Vec::new();
    parts(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data"),
        &mut files,
    );
    files.sort();
    let some = files.len().div_ceil(8);
    let rows: Vec<String> = std::thread::scope(|t| {
        let jobs: Vec<_> = files
            .chunks(some)
            .map(|c| t.spawn(move || compare(c)))
            .collect();
        jobs.into_iter()
            .flat_map(|j| j.join().expect("job"))
            .collect()
    });
    let changed: Vec<&String> = rows.iter().filter(|r| r.lines().count() > 1).collect();
    let mut out = String::new();
    for r in &changed {
        out += &format!("COMPARE {r}\n");
    }
    let (all, read, n) = (files.len(), rows.len(), changed.len());
    out += &format!("COMPARE {all} files, {read} read, {n} changed\n");
    for what in ["READY1", "SMALL1", "READY1 SMALL1"] {
        let n = rows.iter().filter(|r| r.contains(what)).count();
        out += &format!("COMPARE {what}: {n}\n");
    }
    // Not through the macros: the test runner would hide it.
    std::io::Write::write_all(&mut std::io::stderr(), out.as_bytes()).expect("stderr");
}
