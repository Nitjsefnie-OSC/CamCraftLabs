//! Numbered and named parameters: LinuxCNC Documentation 2.9.7, pp. 911 to 920; Tormach
//! Programming - 1100MX, p. 23, and Macro Programming, pp. 1 and 2. Our own programs.
//! CamCraftLabs#663.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use camcraft_postcheck::{Binding, Category, Report, Severity, check};

const LINUXCNC: &str = "linuxcnc";
const PATHPILOT: &str = "tormach-pathpilot";
const NONE: [usize; 0] = [];

fn report(control: &str, program: &str) -> Report {
    let binding = Binding::builtin(control).expect("binding");
    check(program, &binding, None).expect("check")
}

/// `(line, is an error, message)` of each finding about parameters.
fn found(control: &str, program: &str) -> Vec<(usize, bool, String)> {
    let findings = report(control, program).findings.into_iter();
    findings
        .filter(|f| f.check == "parameters")
        .map(|f| {
            assert_eq!(f.category, Category::Parameters);
            (f.line, f.severity == Severity::Error, f.message)
        })
        .collect()
}

/// The lines of the errors of a program that both controls read in the same way.
fn both(program: &str) -> Vec<usize> {
    let one = found(LINUXCNC, program);
    assert_eq!(one, found(PATHPILOT, program), "{program}");
    assert!(one.iter().all(|f| f.1), "{one:?}");
    one.into_iter().map(|f| f.0).collect()
}

/// The reasons of the lines that the check of parameters did not read.
fn not_checked(program: &str) -> Vec<(usize, String)> {
    let skipped = report(LINUXCNC, program).skipped.into_iter();
    let ours =
        skipped.filter(|s| s.reason.contains("not checked") && s.reason.contains("arameter"));
    ours.map(|s| (s.line, s.reason)).collect()
}

#[test]
fn a_name_needs_a_value_above_its_first_use() {
    assert_eq!(both("#<w> = 4\nG1 X#<w> F100\nM30\n"), NONE);
    assert_eq!(both("G1 X#<w> F100\nM30\n"), [1]);
    assert_eq!(both("G1 X#<w> F100\n#<w> = 4\nG1 Y#<w>\nM30\n"), [1]);
    // A line reads all its values before it gives new ones.
    assert_eq!(both("G1 X#<w> #<w> = 4\nM30\n"), [1]);
    assert_eq!(both("#[#<i> + 100] = 2\n##<k> = 2\nM30\n"), [1, 2]);
    // Capitals and spaces do not count, and a name is reported once.
    assert_eq!(both("#<Wide Cut> = 4\nG1 X#<widecut> F100\nM30\n"), NONE);
    assert_eq!(both("G1 X#<w>\nG1 Y#<W>\nM30\n"), [1]);
    let text = &found(LINUXCNC, "G1 X#<w>\nM30\n")[0].2;
    assert_eq!(
        text,
        "#<w> has no value: no line above sets it in the main program"
    );
}

#[test]
fn a_name_that_its_own_line_sets_first_is_a_warning() {
    for line in ["#<w> = [#<w> + 1]", "#<w> = 1 #<b> = #<w>"] {
        for control in [LINUXCNC, PATHPILOT] {
            let one = found(control, &format!("{line}\nG1 X#<w>\nM30\n"));
            assert_eq!(one.len(), 1, "{line}: {one:?}");
            assert_eq!((one[0].0, one[0].1), (1, false), "{line}");
            assert_eq!(found(control, &format!("#<w> = 1\n{line}\nM30\n")), []);
        }
    }
}

#[test]
fn a_global_name_or_a_number_can_have_a_value_from_before() {
    assert_eq!(both("G1 X#<_w> F100\nG1 X#5\nG1 X#<_x>\nM30\n"), NONE);
}

#[test]
fn a_comment_reads_nothing_that_can_fail() {
    assert_eq!(both("(PRINT, #<w>)\nG0 X1 ; #<w>\nM30\n"), NONE);
}

#[test]
fn a_subroutine_has_its_own_names() {
    let program = "#<w> = 4\no1 sub\nG1 X#<w> F100\no1 endsub\no1 call\nM30\n";
    assert_eq!(both(program), [3]);
    let text = &found(LINUXCNC, program)[0].2;
    assert!(
        text.ends_with("in o1, which does not see the names of its caller"),
        "{text}"
    );
    let program = "o1 sub\n#<w> = 4\no1 endsub\no1 call\nG1 X#<w> F100\nM30\n";
    assert_eq!(both(program), [5]);
    // Below the M30 only a call can come to a line.
    let program = "o1 call\nM30\no1 sub\nG1 X#<w> F100\no1 endsub\nG1 X#<v>\n";
    assert_eq!(both(program), [4]);
    // With no call here, a remapped code can set the names.
    assert_eq!(both("o1 sub\nG1 X#<w> F100\no1 endsub\nM2\n"), NONE);
    assert_eq!(
        both("o1 sub\n#<w> = 1\no1 endsub [#<w> + #<v>]\no1 call\nM2\n"),
        [3]
    );
}

#[test]
fn a_name_that_exists_asks_for_can_be_missing() {
    let program = "o1 if [EXISTS[#<w>]]\nG1 X#<w> F100\no1 endif\nM30\n";
    assert_eq!(both(program), NONE);
}

#[test]
fn a_loop_can_set_a_name_for_its_next_pass() {
    let body = "o2 if [#5 GT 0]\nG1 X#<last> F100\no2 endif\n#<last> = #5\n";
    for (start, end) in [
        ("o1 while [#5 LT 3]", "o1 endwhile"),
        ("o1 do", "o1 while [#5 LT 3]"),
        ("o1 repeat [3]", "o1 endrepeat"),
    ] {
        assert_eq!(
            both(&format!("{start}\n{body}{end}\nM30\n")),
            NONE,
            "{start}"
        );
        let other = body.replace("#<last> =", "#<next> =");
        assert_eq!(
            both(&format!("{start}\n{other}{end}\nM30\n")),
            [3],
            "{start}"
        );
        // The next loop does not set it for this one.
        let later = format!("{start}\n{other}{end}\n{}\nM30\n", "#<last> = 1");
        assert_eq!(both(&later), [3], "{start}");
    }
    assert_eq!(
        both("o1 while [#<n> LT 3]\n#<n> = 3\no1 endwhile\nM30\n"),
        [1]
    );
}

#[test]
fn a_branch_can_set_a_name() {
    let program = "o1 if [#5]\n#<w> = 1\no1 else\n#<v> = 1\no1 endif\nG1 X#<w> Y#<v> F100\nM30\n";
    assert_eq!(both(program), NONE);
    // An M30 in a branch does not end the program.
    assert_eq!(both("o1 if [#5]\nM30\no1 endif\nG1 X#<w>\nM30\n"), [4]);
}

#[test]
fn read_only_names() {
    let program = "#<_metric> = 1\n#<_METRIC> = 1\n#<_my_metric> = 1\n#5 = #<_metric>\nM30\n";
    let lines = |c| -> Vec<(usize, bool)> {
        let f = found(c, program).into_iter();
        f.map(|f| (f.0, f.1)).collect()
    };
    assert_eq!(lines(LINUXCNC), [(1, true), (2, true)]);
    // Tormach's mill pages say read-only and name no alarm.
    assert_eq!(lines(PATHPILOT), [(1, false), (2, false)]);
    for name in ["_x", "_w", "_abs_c", "_line", "_ini[emc]version"] {
        let found = found(LINUXCNC, &format!("#<{name}> = 1\nM30\n"));
        assert_eq!(found.len(), 1, "{name}: {found:?}");
    }
    for name in ["_value", "_abs_u", "_hal[pin]"] {
        assert_eq!(
            found(LINUXCNC, &format!("#<{name}> = 1\nM30\n")),
            [],
            "{name}"
        );
    }
}

#[test]
fn numbers_and_exists_on_linuxcnc() {
    for (line, error) in [
        ("#5603 = 1", true),
        ("G1 X#0", true),
        ("#1 = [#99999999999999999999999 + 1]", true),
        // rs274 takes a number here; the page says that it is an error.
        ("o1 repeat [EXISTS[#5]]\no1 endrepeat", false),
        ("#1 = EXISTS[#5 + 1]", true),
        ("#1 = EXISTS[#<w> + 1]", true),
        ("#1 = EXISTS[5", true),
    ] {
        let program = format!("{line}\nM30\n");
        let errors = found(LINUXCNC, &program);
        assert_eq!(errors.len(), 1, "{line}: {errors:?}");
        assert_eq!(errors[0].1, error, "{line}");
        assert_eq!(found(PATHPILOT, &program), [], "{line}");
    }
    assert_eq!(found(LINUXCNC, "#1 = #5602\n#5602 = 2\nM30\n"), []);
}

#[test]
fn what_is_not_certain_is_listed() {
    let program = "#<a> = 1\nM#1\n(text)\nG1 X#<w>\nM30\n";
    assert_eq!(both(program), NONE);
    assert_eq!(not_checked(program)[0].0, 4);
    assert_eq!(not_checked("#<a> = 1\nM#1\nG1 X1 F100\nM30\n"), []);
    let program = "o#1 if [1]\nG1 X#<w>\no#1 endif\nM30\n";
    assert_eq!(both(program), NONE);
    assert_eq!(not_checked(program)[0].0, 1);
    let nested = "o1 sub\no2 sub\nG1 X#<w>\no2 endsub\no1 endsub\no1 call\nM30\n";
    assert_eq!(both(nested), NONE);
    assert_eq!(not_checked(nested)[0].0, 3);
    let m98 = report(LINUXCNC, "M98 P5\nG1 X#<w>\nM30\n");
    assert!(m98.findings.iter().all(|f| f.check != "parameters"));
    assert!(
        m98.skipped
            .iter()
            .any(|s| s.reason.contains("M98 in the program"))
    );
}

#[test]
fn text_after_the_end_is_not_read() {
    assert_eq!(both("%\nG0 X1\n%\nG1 X#<w>\n"), NONE);
    assert_eq!(both("G0 X1\nM30\nG1 X#<w>\n"), NONE);
}

#[test]
fn other_controls_are_not_covered() {
    for control in ["haas-ngc-mill", "fanuc-0if-mc"] {
        let r = report(control, "G1 X#<w>\n#5603 = 1\nM30\n");
        assert!(
            r.not_covered().any(|c| c == Category::Parameters),
            "{control}"
        );
        assert!(r.findings.iter().all(|f| f.check != "parameters"));
    }
}

#[test]
fn the_harness_programs_have_the_findings_of_their_names() {
    let dir =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../harness/postcheck-rs274/parameters");
    let list = std::fs::read_to_string(dir.join("list.txt")).expect("list");
    let names: Vec<&str> = list.lines().filter(|l| !l.starts_with('#')).collect();
    assert_eq!(names.len(), 30);
    for name in names {
        let program = std::fs::read_to_string(dir.join(name)).expect("program");
        let all = report(LINUXCNC, &program).findings;
        let ours: Vec<bool> = found(LINUXCNC, &program).iter().map(|f| f.1).collect();
        let want = match name.split('-').next() {
            Some("fault") => vec![true],
            Some("warn") => vec![false],
            _ => vec![],
        };
        assert_eq!((&ours, all.len()), (&want, want.len()), "{name}: {all:?}");
    }
}

#[test]
fn a_long_program_takes_a_short_time() {
    let mut program = String::from("#<w> = 1\n");
    for i in 0..60_000 {
        program.push_str(&format!("#<a{i}> = [#<w> + #<b{i}>]\n"));
    }
    program.push_str("M30\n");
    let start = Instant::now();
    assert_eq!(found(LINUXCNC, &program).len(), 60_000);
    assert!(start.elapsed() < Duration::from_secs(20));
}
