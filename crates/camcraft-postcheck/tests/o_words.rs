//! O-word subroutines, branches and loops: LinuxCNC Documentation 2.9.7, pp. 989 to 995; Tormach
//! Programming 1100MX, pp. 25 to 27, and G-Code Looping Subroutines Reference, p. 1. Our own programs.
//! CamCraftLabs#663.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use camcraft_postcheck::{Binding, Category, Severity, check};

const LINUXCNC: &str = "linuxcnc";
const PATHPILOT: &str = "tormach-pathpilot";
const BOTH: [&str; 2] = [LINUXCNC, PATHPILOT];

/// `(line, is an error, message)` of each finding about O-words.
fn found(control: &str, program: &str) -> Vec<(usize, bool, String)> {
    let binding = Binding::builtin(control).expect("binding");
    let r = check(program, &binding, None).expect("check");
    r.findings
        .into_iter()
        .filter(|f| f.check == "o-words")
        .map(|f| {
            assert_eq!(f.category, Category::OWords);
            (f.line, f.severity == Severity::Error, f.message)
        })
        .collect()
}

/// The findings of a program that both controls read in the same way.
fn both(program: &str) -> Vec<(usize, bool, String)> {
    let one = found(LINUXCNC, program);
    assert_eq!(one, found(PATHPILOT, program), "{program}");
    one
}

/// Lines and severities only.
fn at(program: &str) -> Vec<(usize, bool)> {
    both(program).into_iter().map(|f| (f.0, f.1)).collect()
}

const GOOD: &str = "\
o100 sub
  o101 if [#1 GT 0]
    G1 X1 F100
    o101 return
  o101 elseif [#1 EQ 0]
    G1 X2 F100
  o101 else
    G1 X3 F100
  o101 endif
o100 endsub [#1]
O<Peck Hole> SUB
  G1 X4 F100
o<peckhole> endsub
o0200 while [#5 LT 3]
  #5 = [#5 + 1]
  o201 if [#5 EQ 2]
    o200 continue
  o201 endif
  o200 break
N50 o200 endwhile
o300 do
  #6 = [#6 + 1]
  o300 break
o300 while [#6 LT 3]
o400 repeat [5]
  o100 call [1] [2]
o400 endrepeat
o<peckhole> call
o<other_file> call
M30
";

#[test]
fn a_good_structure_has_no_finding() {
    assert_eq!(both(GOOD), []);
}

#[test]
fn an_end_with_no_start_is_an_error() {
    for line in [
        "o1 endsub",
        "o1 return",
        "o1 else",
        "o1 elseif [1]",
        "o1 else if [1]",
        "o1 endif",
        "o1 endwhile",
        "o1 endrepeat",
        "o1 break",
        "O1 CONTINUE",
        "o<a b> endif",
    ] {
        assert_eq!(at(&format!("G21\n{line}\nM30\n")), [(2, true)], "{line}");
    }
    let text = &both("o7 endif\nM30\n")[0].2;
    assert_eq!(text, "o7 endif: no open if has this label");
}

#[test]
fn a_wrong_label_is_reported_at_both_lines() {
    let program = "o1 if [#1]\nG0 X1\no2 endif\nM30\n";
    assert_eq!(at(program), [(1, false), (3, true)]);
    let program = "o1 while [#1]\nG0 X1\no1 endif\nM30\n";
    assert_eq!(at(program), [(1, false), (3, true)]);
    // A break or continue needs a while or a do.
    let program = "o1 repeat [3]\no1 continue\no1 endrepeat\nM30\n";
    assert_eq!(at(program), [(2, true)]);
    assert_eq!(at(&program.replace("continue", "break")), [(2, true)]);
    let program = "o1 if [#1]\no1 continue\no1 endif\nM30\n";
    assert_eq!(at(program), [(2, true)]);
    // The pages of Tormach do not agree about a break here.
    let program = program.replace("continue", "break");
    assert_eq!(found(LINUXCNC, &program).len(), 1);
    assert_eq!(found(PATHPILOT, &program), []);
    // A subroutine cannot close or leave a loop of the main program, or the other way round.
    let program = "o1 while [#1]\no2 sub\no1 break\no2 endsub\no1 endwhile\nM30\n";
    assert_eq!(at(program), [(3, true)]);
}

#[test]
fn a_block_with_no_end_is_a_warning_at_its_start() {
    for (start, end) in [
        ("sub", "endsub"),
        ("if [1]", "endif"),
        ("do", "while"),
        ("while [1]", "endwhile"),
        ("repeat [2]", "endrepeat"),
    ] {
        let got = both(&format!("G21\no9 {start}\nG0 X1\nM30\n"));
        assert_eq!((got.len(), got[0].0, got[0].1), (1, 2, false), "{start}");
        assert!(got[0].2.ends_with(&format!("no o9 {end} closes it")));
    }
    // The end of the subroutine comes before the end of its branch.
    let program = "o1 sub\no2 if [#1]\no1 endsub\no1 call\nM30\n";
    assert_eq!(at(program), [(2, false)]);
    // The label of the end is not that of the start.
    assert_eq!(at("o1 sub\nG0 X1\no2 endsub\nM30\n"), [(1, false)]);
}

#[test]
fn a_label_names_one_block() {
    let twice = |a: &str, b: &str| format!("{a}\n{b}\nM30\n");
    let (branch, repeat) = ("o1 if [#1]\no1 endif", "o1 repeat [2]\no1 endrepeat");
    let (wait, last) = ("o1 while [#1]\no1 endwhile", "o1 do\no1 while [#1]");
    let sub = "o1 sub\no1 endsub";
    for first in [branch, repeat, wait, last] {
        for second in [branch, repeat, wait] {
            assert_eq!(at(&twice(first, second)), [(3, true)], "{first} {second}");
        }
        // No fact names an alarm for these two.
        assert_eq!(at(&twice(first, last)), [(3, false)], "{first}");
        assert_eq!(at(&twice(first, sub)), [(3, false)], "{first}");
    }
    assert_eq!(at(&twice(sub, sub)), [(3, false)]);
    // In another subroutine, and with leading zeros or capitals.
    let subs = "o1 sub\no5 if [#1]\no5 endif\no1 endsub\n\
                o2 sub\no5 if [#1]\no5 endif\no2 endsub\nM30\n";
    assert_eq!(at(subs), [(6, false)]);
    assert_eq!(
        at("o01 if [1]\no1 endif\nO1 IF [1]\no1 endif\nM30\n"),
        [(3, true)]
    );
    assert_eq!(
        at("o<A> if [1]\no<a> endif\no<a> if [1]\no<a> endif\nM30\n"),
        [(3, true)]
    );
}

#[test]
fn a_subroutine_stands_above_its_call() {
    // The control comes to the definition. LinuxCNC refuses that (rs274:
    // harness/postcheck-rs274/o-words); Tormach's page names no alarm.
    let above = "o1 call\no1 call\no1 sub\no1 endsub\nM30\n";
    let text = "o1 call: the subroutine is defined below, on line 3";
    assert_eq!(found(LINUXCNC, above), [(1, true, text.into())]);
    assert_eq!(found(PATHPILOT, above), [(1, false, text.into())]);
    // Below the end of the program it does not come to it, and rs274 runs the program.
    for end in ["M30", "M2"] {
        let below = format!("o1 call\no1 call\n{end}\no1 sub\no1 endsub\n");
        let text = "o1 call: the subroutine is defined below the end of the program, on line 4";
        assert_eq!(both(&below), [(1, false, text.into())]);
    }
    // Assignments can stand before and after the M30 (LinuxCNC, p. 921).
    for end in [
        "M30 #1=1",
        "#1=1 M30",
        "N9 M 30 #<m1>=[1]",
        "#1=#2 M02 (end)",
        "#1=[2] M2 #2=3",
    ] {
        let below = format!("o1 call\n{end}\no1 sub\no1 endsub\nOperator notes\n");
        assert_eq!(at(&below), [(1, false)], "{end}");
        for control in BOTH {
            assert!(not_read(control, &below).is_empty(), "{end}");
        }
    }
    // These do not end the program.
    for line in [
        "#<m30>=1",
        "#1=#<m30>",
        "#1=1 (M30)",
        "#1=1 ; M30",
        "#1=30 M3",
        "M300 #1=1",
    ] {
        let above = format!("o1 call\n{line}\no1 sub\no1 endsub\nM30\n");
        assert_eq!(found(LINUXCNC, &above).len(), 1, "{line}");
        assert!(found(LINUXCNC, &above)[0].1, "{line}");
    }
    // An M30 in a branch is not that end.
    let branch = "o1 call\no2 if [#1]\nM30\no2 endif\no1 sub\no1 endsub\nM30\n";
    assert!(found(LINUXCNC, branch)[0].1);
    // Below the second % line the file has ended.
    for end in ["", "M30\n"] {
        let below = format!("%\no1 call\n{end}%\no1 sub\no1 endsub\n");
        assert!(found(LINUXCNC, &below)[0].1);
        assert!(!found(PATHPILOT, &below)[0].1);
    }
    // A call in a definition runs later.
    let inner = "o1 sub\no2 call\no1 endsub\no2 sub\no2 endsub\no1 call\nM30\n";
    assert_eq!(both(inner), []);
}

#[test]
fn a_structure_that_is_not_certain_is_not_reported() {
    for program in [
        // The label comes from an expression.
        "o[#1] if [1]\nG0 X1\no2 endif\nM30\n",
        "o#1 endif\nM30\n",
        // Another word on the line: the keyword cannot be read.
        "o1 if [#1]\nG0 X1\no1 endif M5\nM30\n",
        // The control does not read past the end.
        "G0 X1\nM2\no1 endif\n",
        "%\nG0 X1\n%\no1 endif\n",
        // Program numbers, and comments.
        "O1000 (sub)\nG0 X1\n(o1 endif)\n; o1 endsub\nM30\nO2000\nM99\n",
        "o[#1+2] call\nM30\n",
    ] {
        assert_eq!(both(program), [], "{program}");
    }
    // An M30 in a branch or a definition does not end the file.
    assert_eq!(
        at("o1 if [#1]\nM30\no1 endif\no1 endif\nM30\n"),
        [(4, true)]
    );
}

/// The lines from which the report says that the structure is not checked.
fn not_read(control: &str, program: &str) -> Vec<usize> {
    let binding = Binding::builtin(control).expect("binding");
    let r = check(program, &binding, None).expect("check");
    r.skipped
        .iter()
        .filter(|s| s.reason.starts_with("O-word structure"))
        .map(|s| s.line)
        .collect()
}

#[test]
fn the_report_says_that_the_structure_was_not_read() {
    // Also below more lines than the report keeps.
    let many = "#1 = 1\n".repeat(200);
    for (line, program) in [
        (2, "o1 if [1]\no1 endfi\nM30\no2 endif\n".to_string()),
        (1, "o[#1] if [1]\nG0 X1\no2 endif\nM30\n".to_string()),
        (202, format!("{many}o1 if [1]\no1 endif M5\nM30\n")),
    ] {
        for control in BOTH {
            assert_eq!(not_read(control, &program), [line], "{program}");
        }
        assert!(not_read("haas-ngc-mill", &program).is_empty());
    }
    for control in BOTH {
        assert!(not_read(control, GOOD).is_empty());
    }
}

#[test]
fn text_below_the_end_does_not_switch_the_check_off() {
    for end in ["M30", "M2", "%"] {
        for text in ["Operator notes here", "o1 endfi", "o[#1] if [1]", "O notes"] {
            let program = format!("%\no1 endif\n{end}\n{text}\n");
            assert_eq!(at(&program), [(2, true)], "{program}");
            for control in BOTH {
                assert!(not_read(control, &program).is_empty(), "{program}");
            }
        }
    }
}

#[test]
fn below_a_line_that_may_end_the_program_nothing_is_read() {
    // An M word from an expression, and an M99, which jumps to line 1 (LinuxCNC, p. 991).
    for line in ["M#1", "M[#1 + 1]", "M#1 #2=1", "#2=1 M99", "M99"] {
        let program = format!("o2 endif\no1 call\n{line}\nG0 X1\no1 sub\no1 endsub\nM30\n");
        assert_eq!(at(&program), [(1, true)], "{line}");
        for control in BOTH {
            assert_eq!(not_read(control, &program), [5], "{line}");
            // With no O-word below it there is nothing to say.
            let program = format!("o2 endif\n{line}\nG0 X1\nM30\no1 sub\no1 endsub\n");
            assert!(not_read(control, &program).is_empty(), "{line}");
        }
    }
}

#[test]
fn haas_and_fanuc_have_no_such_rule() {
    for control in ["haas-ngc-mill", "fanuc-0if-mc"] {
        assert_eq!(found(control, "o1 endif\nM30\n"), [], "{control}");
        let r = check("M30\n", &Binding::builtin(control).expect("b"), None).expect("check");
        assert!(r.not_covered().any(|c| c == Category::OWords), "{control}");
    }
}

#[test]
fn a_very_long_program_is_read_in_a_short_time() {
    let start = Instant::now();
    for control in BOTH {
        let deep: String = (0..60_000).map(|n| format!("o{n} if [1]\n")).collect();
        assert_eq!(found(control, &deep).len(), 1000);
        let long: String = (0..60_000)
            .map(|n| format!("o{n} while [0]\no{n} endwhile\n"))
            .collect();
        assert_eq!(found(control, &long), []);
    }
    assert!(start.elapsed() < Duration::from_secs(60));
}

#[test]
fn the_harness_programs_have_the_errors_that_their_names_say() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../harness/postcheck-rs274");
    let Ok(list) = std::fs::read_to_string(dir.join("o-words/list.txt")) else {
        eprintln!("skipped: no harness programs");
        return;
    };
    for name in list.lines().filter(|l| !l.starts_with('#')) {
        let text = std::fs::read_to_string(dir.join("o-words").join(name)).expect("program");
        let errors = found(LINUXCNC, &text).iter().filter(|e| e.1).count();
        assert_eq!(errors, usize::from(name.starts_with("fault")), "{name}");
    }
}
