//! site-hero: the real tool output behind the picture at the top of the Labs tool pages
//! (CamCraftLabs#1490). It runs the same code the browser pages run (the rlib of postcheck-web
//! and formulas-web) and prints its JSON answer, so that scripts/site/heroes.py can show the
//! output of the tool itself, never a drawing of a result the tool did not give.
//! Provenance: our own design; the checks, the rules and the formulas are the workspace
//! crates' own, with their own sources.

use std::process::ExitCode;

use formulas_web::calc;
use postcheck_web::report;
use serde_json::{Value, json};

const USAGE: &str = "usage:
  site-hero postcheck --control <id> --program <file.nc>
      the JSON the post checker page reads (report::check_json) for one control and program
  site-hero formulas --id <calculator> --values <json-object>
      {\"info\": the calculator's record, \"compute\": the JSON the formulas page reads}
  site-hero --list-controls | --list-formulas";

/// The arguments after a flag that takes a value.
fn value(args: &[String], flag: &str) -> Result<String, String> {
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == flag {
            return it
                .next()
                .cloned()
                .ok_or_else(|| format!("{flag} needs a value"));
        }
    }
    Err(format!("{flag} is missing"))
}

fn list_controls() -> String {
    report::controls_json()
}

fn list_formulas() -> String {
    calc::calculators_json()
}

fn calculator(id: &str) -> Result<Value, String> {
    let list: Vec<Value> = serde_json::from_str(&calc::calculators_json())
        .map_err(|e| format!("calculators JSON: {e}"))?;
    list.into_iter()
        .find(|c| c.get("id").and_then(Value::as_str) == Some(id))
        .ok_or_else(|| format!("no calculator {id:?}"))
}

fn postcheck(args: &[String]) -> Result<String, String> {
    let control = value(args, "--control")?;
    let program = std::fs::read_to_string(value(args, "--program")?)
        .map_err(|e| format!("the program file: {e}"))?;
    Ok(report::check_json(&control, "", &program))
}

fn formulas(args: &[String]) -> Result<String, String> {
    let id = value(args, "--id")?;
    let values = value(args, "--values")?;
    let info = calculator(&id)?;
    let compute: Value = serde_json::from_str(&calc::compute_json(&id, &values))
        .map_err(|e| format!("compute JSON: {e}"))?;
    Ok(json!({"info": info, "compute": compute}).to_string())
}

fn run(args: &[String]) -> Result<String, String> {
    match args.first().map(String::as_str) {
        Some("postcheck") => postcheck(&args[1..]),
        Some("formulas") => formulas(&args[1..]),
        Some("--list-controls") => Ok(list_controls()),
        Some("--list-formulas") => Ok(list_formulas()),
        _ => Err(USAGE.to_string()),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("site-hero: {message}");
            ExitCode::FAILURE
        }
    }
}
