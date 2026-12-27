//! Tests of the parameter reader (CamCraftLabs#663).

use super::*;

#[test]
fn uses_of_a_line() {
    let name = |n: &str| Param::Name(n.into());
    let line = |s: &str| uses(&squeeze(s));
    assert_eq!(
        line("N5 #<A b> = [#5 + #<c>] #6=1 (#<no>)"),
        [
            Use::Set(name("ab")),
            Use::Read(Param::Number(5)),
            Use::Read(name("c")),
            Use::Set(Param::Number(6)),
        ]
    );
    assert_eq!(line("##<i> = 2"), [Use::Read(name("i"))]);
    assert_eq!(line("#[#<i>+1] = 2"), [Use::Read(name("i"))]);
    assert_eq!(
        line("o1 if [EXISTS[#<x>] AND EXISTS[#5]]"),
        [Use::Test("x".into()), Use::TestNumber]
    );
    assert_eq!(line("#<_ini[a]b>=1"), [Use::Set(name("_ini[a]b"))]);
    assert_eq!(line("G1 X#<é> Y#<open"), [Use::Read(name("é"))]);
    assert_eq!(line("G1 X[EXISTS[#<open"), [Use::BadTest]);
}

#[test]
fn a_range_of_axes_covers_its_names() {
    assert!(covers("#<_x>", "_x") && !covers("#<_x>", "_y"));
    assert!(covers("#<_y>-#<_w>", "_a") && !covers("#<_y>-#<_w>", "_x"));
    assert!(covers("#<_abs_x>-#<_abs_c>", "_abs_b"));
    assert!(!covers("#<_abs_x>-#<_abs_c>", "_abs_u"));
    assert!(!covers("#<_abs_x>-#<_abs_c>", "_a"));
}
