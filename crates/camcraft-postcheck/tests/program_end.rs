//! The end of a program: LinuxCNC Documentation 2.9.7, p. 908; FANUC D74F-0210-PB11/02.1, p. 111; Haas
//! Mill Programming Workbook 2015, p. 28; PathPilot by our own rule. Our own programs. CamCraftLabs#663.

use std::path::PathBuf;

use camcraft_postcheck::{Binding, Category, Cite, Severity, check};

const LINUXCNC: &str = "linuxcnc";
const PATHPILOT: &str = "tormach-pathpilot";
const HAAS: &str = "haas-ngc-mill";
const FANUC: &str = "fanuc-0if-mc";
const ALL: [&str; 4] = [LINUXCNC, PATHPILOT, HAAS, FANUC];

/// `(line, severity, page)` of each finding about the end; page 0 is the own rule.
fn ends(control: &str, program: &str) -> Vec<(usize, Severity, u32)> {
    let binding = Binding::builtin(control).expect("binding");
    let r = check(program, &binding, None).expect("check");
    r.findings
        .iter()
        .filter(|f| f.check == "program-end")
        .map(|f| {
            assert_eq!(f.category, Category::ProgramEnd);
            let page = match &f.cite {
                Cite::Fact { fact, .. } => fact.page,
                Cite::Own { .. } => 0,
                other => panic!("{other:?}"),
            };
            (f.line, f.severity, page)
        })
        .collect()
}

#[test]
fn a_file_that_was_cut_off_is_reported_at_its_last_block() {
    let cut = "G21 G90\nS1000 M3\nG1 X1 F100\nG1 X2\n\n(a note)\n";
    assert_eq!(ends(LINUXCNC, cut), [(4, Severity::Error, 908)]);
    assert_eq!(ends(FANUC, cut), [(4, Severity::Error, 111)]);
    assert_eq!(ends(PATHPILOT, cut), [(4, Severity::Warning, 0)]);
    assert_eq!(ends(HAAS, cut), [(4, Severity::Warning, 0)]);
}

#[test]
fn an_end_code_ends_the_program() {
    for control in ALL {
        for end in [
            "M2",
            "M02",
            "M30",
            "m30",
            "M99",
            "G0 Z5 M30",
            "N90 M30 (end)",
        ] {
            let program = format!("G21\nG0 X1\n{end}\n");
            assert_eq!(ends(control, &program), [], "{control} {end}");
        }
        for other in ["M0", "M1", "M3", "M300", "(M30)", "M20"] {
            let program = format!("G21\nG0 X1\n{other}\n");
            assert_eq!(ends(control, &program).len(), 1, "{control} {other}");
        }
    }
    assert_eq!(ends(HAAS, "G0 X1\nM199\n"), []);
    assert_eq!(ends(LINUXCNC, "G0 X1\nM199\n").len(), 1);
}

#[test]
fn two_percent_lines_end_a_program_on_linuxcnc_only() {
    let program = "%\nG21\nG0 X1\n%\n";
    assert_eq!(ends(LINUXCNC, program), []);
    assert_eq!(ends(FANUC, program), [(3, Severity::Error, 111)]);
    assert_eq!(ends(HAAS, program), [(3, Severity::Warning, 0)]);
    // A percent line at the end only is no pair.
    let one = "G21\nG0 X1\n%\n";
    assert_eq!(ends(LINUXCNC, one), [(2, Severity::Error, 908)]);
}

#[test]
fn a_first_percent_line_needs_a_second_one() {
    let program = "\n%\nG21\nM30\n";
    assert_eq!(ends(LINUXCNC, program), [(4, Severity::Warning, 908)]);
    assert_eq!(ends(HAAS, program), [(4, Severity::Warning, 28)]);
    assert_eq!(ends(FANUC, program), []);
    assert_eq!(ends(PATHPILOT, program), []);
    for closed in [
        "%\nM30\n%\n",
        "\u{feff}%\nM30\n%",
        "%O1000\nM30\n%\n",
        "M30\n",
    ] {
        assert_eq!(ends(HAAS, closed), [], "{closed:?}");
    }
    // Cut off before the end code: both are said.
    let cut = "%\nG21\nG0 X1\n";
    assert_eq!(
        ends(LINUXCNC, cut),
        [(3, Severity::Error, 908), (3, Severity::Warning, 908)]
    );
}

#[test]
fn each_numbered_program_of_the_file_has_its_own_end() {
    let both = "%\nO1000 (main)\nG0 X1\nM98 P2000\nM30\nO2000\nG0 X2\nM99\n%\n";
    let sub_cut = "%\nO1000 (main)\nG0 X1\nM98 P2000\nM30\nO2000\nG0 X2\nG0 X3\n%\n";
    let main_cut = "%\nO1000 (main)\nG0 X1\nM98 P2000\nO2000\nG0 X2\nM99\n%\n";
    assert_eq!(ends(FANUC, both), []);
    assert_eq!(ends(FANUC, sub_cut), [(8, Severity::Error, 111)]);
    assert_eq!(ends(FANUC, main_cut), [(4, Severity::Error, 111)]);
    // A jump back above the end does not end the program; one in its last block does.
    assert_eq!(ends(FANUC, "N1 G0 X1\nGOTO 1\nN2 G0 X2\n").len(), 1);
    assert_eq!(ends(FANUC, "N1 G0 X1\nIF [#1 LT 2] GOTO 1\n").len(), 1);
    // A local subprogram and an alarm block after M30 belong to the program above.
    assert_eq!(ends(FANUC, "O1\nM30\nN100 G0 X1\nM99\n"), []);
    assert_eq!(ends(FANUC, "O1\nM30\nN900 #3000=1 (NO TOOL)\n"), []);
}

#[test]
fn an_end_that_may_be_there_is_not_reported() {
    for control in ALL {
        for end in [
            "GOTO 10",
            "IF [#1 EQ 1] THEN M30",
            "M#1",
            "M[#2]",
            "o100 endsub",
            "M30 (not closed",
            "#1=2 M30",
        ] {
            let program = format!("G21\nN10 G0 X1\n{end}\n");
            assert_eq!(ends(control, &program), [], "{control} {end}");
        }
        for not in ["#1=30", "G0 X#1", "G0 X1 X2"] {
            let program = format!("G21\nN10 G0 X1\n{not}\n");
            assert_eq!(ends(control, &program).len(), 1, "{control} {not}");
        }
        assert_eq!(ends(control, ""), [], "{control}");
        assert_eq!(ends(control, "%\nO1000\n(only a head)\n%\n"), []);
    }
}

#[test]
fn an_m_in_a_print_line_a_name_or_a_longer_word_is_no_end() {
    for control in ALL {
        for not in [
            "DPRNT[DIAM#100[43]]",
            "DPRNT[M30]",
            "BPRNT[M#100[3]]",
            "#1=PRM[3201]",
            "#<m30>=1",
            "o<m30> call",
        ] {
            let program = format!("G21 G90\nS1000 M3\nG1 X1 F100\n{not}\nG1 X2\n");
            assert_eq!(ends(control, &program).len(), 1, "{control} {not}");
        }
        for end in [
            "IF [#1 EQ [2+1]] THEN M30",
            "M#<code>",
            "M[#1]",
            "#1=PRM[3201] M30",
            "G0 X M30",
        ] {
            let program = format!("G21\n{end}\nN10 G0 X1\n");
            assert_eq!(ends(control, &program), [], "{control} {end}");
        }
    }
}

#[test]
fn a_program_number_with_other_words_starts_a_program() {
    let cut = "O1000 G90\nG0 X1\nM30\nO2000 G90\nG0 X2\n";
    assert_eq!(ends(FANUC, cut), [(5, Severity::Error, 111)]);
    assert_eq!(ends(FANUC, "O1000\nM30\nN1 O2000 G90\n").len(), 1);
    assert_eq!(ends(FANUC, &format!("{cut}M99\n")), []);
    assert_eq!(ends(FANUC, "O1000 M30\n"), []);
}

#[test]
fn a_subroutine_above_the_program_does_not_end_it() {
    let sub = "o100 sub\nG0 X1\no100 endsub\n";
    assert_eq!(ends(LINUXCNC, &format!("{sub}o100 call\nM2\n")), []);
    assert_eq!(
        ends(LINUXCNC, &format!("{sub}G21\nG0 X2\n")),
        [(5, Severity::Error, 908)]
    );
}

#[test]
fn the_harness_programs_have_the_ends_that_their_names_say() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../harness/postcheck-rs274");
    let Ok(list) = std::fs::read_to_string(dir.join("program-end/list.txt")) else {
        eprintln!("skipped: no harness programs");
        return;
    };
    for name in list.lines().filter(|l| !l.starts_with('#')) {
        let text = std::fs::read_to_string(dir.join("program-end").join(name)).expect("program");
        let errors = ends(LINUXCNC, &text)
            .iter()
            .filter(|e| e.1 == Severity::Error)
            .count();
        assert_eq!(errors, usize::from(name.starts_with("cut")), "{name}");
    }
}
