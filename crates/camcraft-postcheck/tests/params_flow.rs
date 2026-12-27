//! Parameters in lines that the control does not come to: below a `return`, `break`, `continue`, M2
//! or M30, and in a subroutine that no line that runs calls. LinuxCNC Documentation 2.9.7, pp. 908
//! and 990 to 995. Our own programs. CamCraftLabs#663.

use std::time::{Duration, Instant};

use camcraft_postcheck::{Binding, check};

const NONE: [usize; 0] = [];

/// The lines with a finding about parameters, the same on both controls, and the lines from which
/// they are not checked.
fn lines(program: &str) -> (Vec<usize>, Vec<usize>) {
    let one = |control| {
        let binding = Binding::builtin(control).expect("binding");
        let r = check(program, &binding, None).expect("check");
        let found = r.findings.iter().filter(|f| f.check == "parameters");
        let skipped = r.skipped.iter();
        let skipped = skipped.filter(|s| s.reason.starts_with("parameters not checked"));
        (
            found.map(|f| f.line).collect(),
            skipped.map(|s| s.line).collect(),
        )
    };
    let linuxcnc = one("linuxcnc");
    assert_eq!(linuxcnc, one("tormach-pathpilot"), "{program}");
    linuxcnc
}

fn found(program: &str) -> Vec<usize> {
    let (found, skipped) = lines(program);
    assert_eq!(skipped, NONE, "{program}");
    found
}

/// The body in a subroutine that the program calls: its first line is line 2.
fn in_sub(body: &str) -> Vec<usize> {
    found(&format!("o1 sub\n{body}\no1 endsub\no1 call\nM2\n"))
}

#[test]
fn a_line_below_a_return_does_not_run() {
    assert_eq!(in_sub("o1 return\n#1 = #<w>"), NONE);
    assert_eq!(in_sub("o1 return [#<w>]\n#1 = #<v>"), [2]);
    // The endsub does not run either.
    assert_eq!(
        found("o1 sub\no1 return\no1 endsub [#<w>]\no1 call\nM2\n"),
        NONE
    );
    // A return ends the subroutine and not the program.
    assert_eq!(
        found("o1 sub\no1 return\no1 endsub\no1 call\n#1 = #<w>\nM2\n"),
        [5]
    );
}

#[test]
fn a_return_in_a_branch_ends_only_that_branch() {
    assert_eq!(
        in_sub("o2 if [#1]\no1 return\n#2 = #<w>\no2 endif\n#3 = 1"),
        NONE
    );
    assert_eq!(in_sub("o2 if [#1]\no1 return\no2 endif\n#3 = #<w>"), [5]);
    assert_eq!(
        in_sub("o2 if [#1]\no1 return\no2 elseif [#<w>]\n#3 = #<v>\no2 endif"),
        [4, 5]
    );
    // Each branch returns.
    let all = "o2 if [#1]\no1 return\no2 elseif [#2]\no1 return\no2 else\no1 return\no2 endif";
    assert_eq!(in_sub(&format!("{all}\n#3 = #<w>")), NONE);
    let not_all = all.replace("o2 elseif [#2]\no1 return", "o2 elseif [#2]\n#5 = 1");
    assert_eq!(in_sub(&format!("{not_all}\n#3 = #<w>")), [9]);
    // An if below the return stays below it.
    assert_eq!(
        in_sub("o1 return\no2 if [#1]\n#3 = #<w>\no2 else\n#3 = #<w>\no2 endif\n#3 = #<w>"),
        NONE
    );
}

#[test]
fn a_loop_goes_on_below_a_break_or_a_continue() {
    for key in ["break", "continue"] {
        let body = format!("o2 while [#1]\no2 {key}\n#2 = #<w>\no2 endwhile");
        assert_eq!(in_sub(&body), NONE, "{key}");
        assert_eq!(in_sub(&format!("{body}\n#2 = #<v>")), [6], "{key}");
        let body = format!("o2 while [#1]\no3 if [#2]\no2 {key}\no3 endif\n#2 = #<w>\no2 endwhile");
        assert_eq!(in_sub(&body), [6], "{key}");
    }
    // The condition of a do runs after a continue and not after a break or a return.
    let of_do = |line: &str| in_sub(&format!("o2 do\n{line}\no2 while [#<w>]\n#2 = #<v>"));
    assert_eq!(of_do("o2 continue"), [4, 5]);
    assert_eq!(of_do("o2 break"), [5]);
    assert_eq!(of_do("o1 return"), NONE);
    // A while or a repeat can run no pass at all.
    for (start, end) in [
        ("o2 while [#1]", "o2 endwhile"),
        ("o2 repeat [#1]", "o2 endrepeat"),
    ] {
        let body = format!("{start}\no1 return\n#2 = #<w>\n{end}\n#2 = #<v>");
        assert_eq!(in_sub(&body), [6], "{start}");
    }
}

#[test]
fn an_end_in_a_branch_ends_that_branch() {
    assert_eq!(
        found("o1 if [#5]\nM30\nG1 X#<w>\no1 endif\n#1 = 1\nM30\n"),
        NONE
    );
    assert_eq!(
        found("o1 if [#5]\nM30\no1 else\nM2\no1 endif\nG1 X#<w>\nM30\n"),
        NONE
    );
}

#[test]
fn a_subroutine_can_end_the_program() {
    let end = |body: &str| format!("o1 sub\n{body}\no1 endsub\no1 call\n#1 = #<w>\nM2\n");
    assert_eq!(found(&end("M2\n#1 = #<v>")), NONE);
    assert_eq!(found(&end("o2 if [#1]\nM2\no2 endif")), [7]);
    assert_eq!(found(&end("o2 if [#1]\no1 return\no2 endif\nM2")), [8]);
    // Through another one, and with the definitions below.
    let below = "o1 call\n#1 = #<w>\nM2\no1 sub\no2 call\no1 endsub\no2 sub\nM30\no2 endsub\n";
    assert_eq!(found(below), NONE);
}

#[test]
fn a_call_that_does_not_run_calls_nothing() {
    let sub = "o1 sub\n#1 = #<w>\no1 endsub\n";
    for end in ["M2", "M30"] {
        assert_eq!(found(&format!("{sub}{end}\no1 call\n")), NONE);
        assert_eq!(found(&format!("{sub}o1 call\n{end}\no1 call\n")), [2]);
    }
    assert_eq!(found(&format!("%\n{sub}%\no1 call\n")), NONE);
    // A call in a subroutine counts when that one is called, also below the end.
    let two = format!("{sub}o2 sub\no1 call\no2 endsub\n");
    assert_eq!(found(&format!("{two}M2\n")), NONE);
    assert_eq!(found(&format!("{two}o2 call\nM2\n")), [2]);
    assert_eq!(found(&format!("o2 call\nM2\n{two}")), [4]);
    assert_eq!(
        found(&format!(
            "{sub}o2 sub\no2 return\no1 call\no2 endsub\no2 call\nM2\n"
        )),
        NONE
    );
}

#[test]
fn a_subroutine_that_cannot_be_followed_is_listed() {
    let head = "#<a> = 1\no1 call\nM2\no1 sub\n";
    let label = format!("{head}o#1 if [#2]\no1 return\no#1 endif\n#1 = #<w>\no1 endsub\n");
    assert_eq!(lines(&label), (vec![], vec![5]));
    let end = format!("{head}M#1\n#1 = #<w>\no1 endsub\n");
    assert_eq!(lines(&end), (vec![], vec![6]));
    // The lines above the stop are checked.
    let above = format!("{head}#1 = #<w>\nM#1\n#1 = #<v>\no1 endsub\n");
    assert_eq!(lines(&above), (vec![5], vec![7]));
}

#[test]
fn a_name_of_a_loop_that_is_not_read_to_its_end_is_not_reported() {
    for end in ["M#3", "M99"] {
        let program = format!(
            "o1 while [#1]\no2 if [#2]\nG1 X#<a> F1\no2 endif\n{end}\n#<a> = 1\no1 endwhile\nM2\n"
        );
        assert_eq!(lines(&program), (vec![], vec![6]), "{end}");
    }
    // Above the loop it is certain.
    let above = "#1 = #<b>\no1 while [#1]\n#2 = #<a>\nM#3\n#<a> = 1\no1 endwhile\nM2\n";
    assert_eq!(lines(above), (vec![1], vec![5]));
    // The line that asks for the name is below the stop.
    let asked = "o1 if [#1]\n#2 = #<a>\no1 endif\nM#3\n#4 = EXISTS[#<a>]\nM2\n";
    assert_eq!(lines(asked), (vec![], vec![5]));
}

#[test]
fn a_call_of_a_subroutine_that_is_not_read_is_not_certain_to_come_back() {
    let subs = "M2\no1 sub\nM#5\no1 endsub\no2 sub\nM2\no2 endsub\n";
    for line in ["#1 = #<b>", "#<_metric> = 1"] {
        assert_eq!(
            lines(&format!("o2 call\n{line}\n{subs}")),
            (vec![], vec![2])
        );
        // Through another one, which is read.
        let other = format!("o3 call\n{line}\nM2\no3 sub\no2 call\no3 endsub\n{subs}");
        assert_eq!(lines(&other), (vec![], vec![2]));
    }
    // The O-words are not read below an M word from an expression in the main program.
    let cut = "o1 call\n#1 = #<b>\nM#5\no2 if [#1]\no2 endif\nM2\no1 sub\nM2\no1 endsub\n";
    assert_eq!(lines(cut), (vec![], vec![2]));
    // The lines above the call, and a subroutine that can come back all the same.
    let above = format!("#1 = #<a>\no2 call\n#1 = #<b>\n{subs}");
    assert_eq!(lines(&above), (vec![1], vec![3]));
    let back = "o3 sub\no4 if [#1]\no3 return\no4 endif\no2 call\no3 endsub\n";
    let back = format!("{back}o3 call\n#1 = #<b>\n{subs}");
    assert_eq!(lines(&back), (vec![8], vec![11]));
    // A name that a line below the call sets, for the next pass of the loop.
    let of_loop =
        "o5 while [#1]\no6 if [#2]\n#3 = #<a>\no6 endif\no2 call\n#<a> = 1\no5 endwhile\n";
    assert_eq!(lines(&format!("{of_loop}{subs}")), (vec![], vec![6]));
}

/// `o1` calls `o2`, and so on to the last one, which has this line.
fn chain(calls: usize, last: &str) -> String {
    let subs = (1..calls).map(|i| format!("o{i} sub\no{} call\no{i} endsub\n", i + 1));
    let subs: String = subs.collect();
    format!("o1 call\n#1 = #<b>\nM2\n{subs}o{calls} sub\n{last}\no{calls} endsub\n")
}

#[test]
fn a_long_chain_of_calls_is_followed_or_listed() {
    // The control runs 10 calls inside each other.
    for calls in 1..=10 {
        assert_eq!(found(&chain(calls, "M2")), NONE, "{calls}");
        assert_eq!(found(&chain(calls, "G4 P1")), [2], "{calls}");
        assert_eq!(lines(&chain(calls, "M#3")), (vec![], vec![2]), "{calls}");
    }
    for calls in [11, 12, 13, 14, 40] {
        for last in ["M2", "M#3"] {
            assert_eq!(lines(&chain(calls, last)).0, NONE, "{calls} {last}");
        }
        assert_eq!(found(&chain(calls, "G4 P1")), [2], "{calls}");
    }
    assert_eq!(lines(&chain(40, "M2")), (vec![], vec![2]));
}

#[test]
fn a_call_below_the_stop_is_listed_for_the_parameters_of_its_subroutine() {
    let program = |line: &str| format!("o1 sub\n{line}\no1 endsub\nM#7\no1 call\nM2\n");
    assert_eq!(lines(&program("#1 = #<a>")), (vec![], vec![5]));
    // All parameters of the program are checked.
    let read = format!("#2 = 1\n{}", program("G4 P1"));
    assert_eq!(lines(&read), (vec![], vec![]));
}

#[test]
fn a_subroutine_that_is_not_called_has_no_finding_of_any_kind() {
    let sub = "o1 sub\n#<_metric> = 1\no1 endsub\n";
    assert_eq!(found(&format!("{sub}M2\n")), NONE);
    assert_eq!(found(&format!("{sub}M2\no1 call\n")), NONE);
    assert_eq!(found(&format!("{sub}o1 call\nM2\n")), [2]);
}

#[test]
fn a_break_can_leave_an_if() {
    let program = "o3 if [#1]\no3 break\n#2 = #<a>\no3 else\nM2\no3 endif\n#2 = #<b>\nM2\n";
    assert_eq!(found(program), [7]);
}

#[test]
fn many_blocks_and_calls_take_a_short_time() {
    let start = Instant::now();
    let mut deep = String::from("#<a> = 1\n");
    let mut chain = String::from("o1 call\nM2\n");
    for i in 1..30_000 {
        deep.push_str(&format!("o{i} if [#<a>]\n"));
        chain.push_str(&format!("o{i} sub\no{} call\no{i} endsub\n", i + 1));
    }
    assert_eq!(lines(&deep).1.len(), 1);
    chain.push_str("o30000 sub\n#1 = #<w>\nM2\no30000 endsub\n");
    // Too long to follow: the first line with a parameter is listed.
    assert_eq!(lines(&chain), (vec![], vec![90_001]));
    assert!(start.elapsed() < Duration::from_secs(20));
}
