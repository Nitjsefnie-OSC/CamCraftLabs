//! For the tests that check a part of a program: a part has no program end, and that is a finding of
//! its own (tests/program_end.rs). Our own code (CamCraftLabs#663).

use camcraft_postcheck::{Binding, Error, Limits, Report};

/// [`camcraft_postcheck::check`] without the findings about the end of the program.
pub fn check(program: &str, binding: &Binding, limits: Option<&Limits>) -> Result<Report, Error> {
    let mut report = camcraft_postcheck::check(program, binding, limits)?;
    report.findings.retain(|f| f.check != "program-end");
    Ok(report)
}
