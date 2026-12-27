//! G codes that the control does not have: LinuxCNC Documentation 2.9.7, p. 929; Tormach Knowledge Base,
//! Post Processor Guidelines, pp. 1 and 2, and Programming 1100MX, p. 4. Our own programs; those of
//! the rs274 lane are in `harness/postcheck-rs274/g-codes`. CamCraftLabs#663.

use std::path::PathBuf;

use camcraft_ncfacts::FactSet;
use camcraft_nclint::token::parse_code;
use camcraft_postcheck::{
    Binding, Category, Cite, GCodeSet, Report, Rule, Severity, check, verify,
};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn run(control: &str, body: &str) -> Report {
    let binding = Binding::builtin(control).expect("binding");
    check(body, &binding, None).expect("check")
}

/// `(line, message, severity, page)` of each finding of this check.
fn hits(control: &str, body: &str) -> Vec<(usize, String, Severity, u32)> {
    run(control, body)
        .findings
        .iter()
        .filter(|f| f.check == "g-codes")
        .map(|f| {
            assert_eq!(f.category, Category::GCodes);
            let page = match &f.cite {
                Cite::Fact { fact, .. } => fact.page,
                other => panic!("not a fact: {other:?}"),
            };
            (f.line, f.message.clone(), f.severity, page)
        })
        .collect()
}

/// The codes that the LinuxCNC rule lists as defined.
fn linuxcnc_codes() -> Vec<String> {
    let binding = Binding::builtin("linuxcnc").expect("binding");
    binding
        .rules
        .iter()
        .find_map(|r| match r {
            Rule::GCodes {
                set: GCodeSet::AllBut(codes),
                ..
            } => Some(codes.clone()),
            _ => None,
        })
        .expect("a list of codes")
}

#[test]
fn a_code_that_linuxcnc_does_not_have_is_an_error() {
    for code in [
        "G9", "G12", "G15", "G31", "G43.4", "G5.4", "G50", "G51", "G54.1", "G65", "G68", "G69",
        "G77",
    ] {
        let expected = format!("{code}: the control has no such G code");
        assert_eq!(
            hits("linuxcnc", &format!("G21 G90\n{code} P1\n")),
            [(2, expected, Severity::Error, 929)],
            "{code}"
        );
    }
}

#[test]
fn a_number_above_99_is_reported_once_with_its_own_fact() {
    for (body, code) in [("G187 P1", "G187"), ("g154p2", "G154"), ("G100", "G100")] {
        let expected = format!("{code}: the highest G number of the control is 99");
        assert_eq!(
            hits("linuxcnc", body),
            [(1, expected, Severity::Error, 929)],
            "{body}"
        );
    }
}

#[test]
fn each_code_of_a_block_is_read_and_moves_are_found_too() {
    let r = hits(
        "linuxcnc",
        "G21 G90 G54 G0 X0 Y0\nG0 G9 G187 X1\nG68 X0 Y0 R90\n",
    );
    let lines: Vec<usize> = r.iter().map(|h| h.0).collect();
    assert_eq!(lines, [2, 2, 3], "{r:?}");
}

#[test]
fn every_code_that_linuxcnc_has_passes() {
    for code in linuxcnc_codes() {
        assert!(hits("linuxcnc", &code).is_empty(), "{code}");
    }
    for body in [
        "G01 X1 F100",
        "g059.1",
        "G38.20 Z-1 F10",
        "(G187) M30 ; G68",
    ] {
        assert!(hits("linuxcnc", body).is_empty(), "{body}");
    }
}

#[test]
fn pathpilot_warns_for_the_codes_its_pages_exclude() {
    for (code, page) in [
        ("G8", 4),
        ("G9", 1),
        ("G12", 1),
        ("G13", 1),
        ("G15", 2),
        ("G16", 2),
        ("G52", 1),
        ("G74", 1),
        ("G87", 1),
    ] {
        let expected = format!("{code} is not supported on this control");
        assert_eq!(
            hits("tormach-pathpilot", &format!("{code} X1")),
            [(1, expected, Severity::Warning, page)],
            "{code}"
        );
    }
    // The pages disagree about these, or say nothing.
    for code in ["G7", "G76", "G88", "G95", "G96", "G187", "G68"] {
        assert!(hits("tormach-pathpilot", code).is_empty(), "{code}");
    }
}

#[test]
fn a_control_with_no_fact_is_not_covered() {
    for (control, covered) in [
        ("linuxcnc", true),
        ("tormach-pathpilot", true),
        ("haas-ngc-mill", false),
        ("fanuc-0if-mc", false),
    ] {
        let r = run(control, "G5.4\n");
        let open = r.not_covered().any(|c| c == Category::GCodes);
        assert_eq!(open, !covered, "{control}");
    }
    assert!(hits("haas-ngc-mill", "G5.4").is_empty());
}

#[test]
fn the_list_is_that_of_the_facts() {
    let dir = root().join("data/ncfacts");
    if !dir.is_dir() {
        eprintln!("skipped: no data/ncfacts");
        return;
    }
    let facts = FactSet::load(&dir).expect("ncfacts data loads");
    let codes = linuxcnc_codes();
    let listed: Vec<_> = codes.iter().map(|c| parse_code(c).expect("code")).collect();
    // A code that a new fact names must join the list, or a good program would be refused.
    for f in facts.iter().filter(|f| f.control == "linuxcnc") {
        let first = f.subject.split(' ').next().unwrap_or_default();
        if let Ok(code) = parse_code(first)
            && code.0 == 'G'
        {
            assert!(listed.contains(&code), "{} is not in the list", f.subject);
        }
    }
    // A listed code with no fact is a problem of the binding.
    let mut b = Binding::builtin("linuxcnc").expect("binding");
    for r in &mut b.rules {
        if let Rule::GCodes {
            set: GCodeSet::AllBut(codes),
            ..
        } = r
        {
            codes.push("G187".into());
        }
    }
    let problems = verify(&b, &facts);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains("G187 has no fact"), "{problems:?}");
}

#[test]
fn the_programs_of_the_rs274_lane() {
    let dir = root().join("harness/postcheck-rs274/g-codes");
    let read = |name: &str| std::fs::read_to_string(dir.join(name)).ok();
    let (Some(faults), Some(clean)) = (read("faults.ngc"), read("clean.ngc")) else {
        eprintln!("skipped: no harness programs");
        return;
    };
    for (text, expected) in [(faults, (8..=22).collect()), (clean, Vec::new())] {
        let r = run("linuxcnc", &text);
        assert_eq!(r.skipped_total, 0, "{:?}", r.skipped);
        let lines: Vec<usize> = r.findings.iter().map(|f| f.line).collect();
        assert_eq!(lines, expected, "{:?}", r.findings);
    }
}
