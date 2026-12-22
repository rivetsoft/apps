//! `rivet-calc mcp`: Rivet Calc's tools for AI assistants, served by `rivet-tools` on standard
//! input and output, with no window. Each tool is declared once in `tools()`: what it does, its
//! arguments' schema and whether it reads, changes or destroys something. The AI Tools page in
//! Preferences lists the same tools. The rules are in docs/app-tools.md.

use rivet_tools::{App, Tool, answer, refused};
use serde_json::{Value, json};

use crate::calc::decimal::{self, Angle};

const INSTRUCTIONS: &str = "Tools for Rivet Calc: A calculator with standard, scientific and programmer modes, and a history of your calculations.";

/// The tools, as Preferences lists them and the tool server serves them.
pub fn tools() -> Vec<Tool> {
    vec![
        Tool::reads("about", "About Rivet Calc", "Rivet Calc's version, and what it is for.", json!({ "type": "object", "properties": {}, "additionalProperties": false })),
        Tool::reads(
            "calculate",
            "Calculate",
            "Work out a calculation with exact decimal arithmetic, such as (18.5+4.25)*3 or sin(30).",
            json!({ "type": "object", "properties": { "expression": { "type": "string" }, "angle": { "type": "string", "enum": ["deg", "rad"], "description": "The unit angles are in. Degrees unless said." } }, "required": ["expression"], "additionalProperties": false }),
        ),
    ]
}

fn calculate(args: &Value) -> Value {
    let Some(expression) = args["expression"].as_str() else { return refused("Give the calculation as expression.") };
    let zero = decimal::Value::zero();
    let angle = args["angle"].as_str().and_then(Angle::parse).unwrap_or_default();
    match decimal::evaluate(expression, decimal::Context { ans: &zero, mem: &zero, angle }) {
        Ok(v) => {
            let (text, exact) = decimal::format(&v, decimal::Format::default());
            answer(text.clone(), json!({ "answer": text, "exact": exact }))
        }
        Err(e) => refused(e.words()),
    }
}

fn call(name: &str, args: &Value) -> Value {
    match name {
        "calculate" => calculate(args),
        "about" => answer(format!("Rivet Calc {}: A calculator with standard, scientific and programmer modes, and a history of your calculations.", env!("CARGO_PKG_VERSION")), json!({ "version": env!("CARGO_PKG_VERSION") })),
        other => refused(format!("There's no tool called {other}.")),
    }
}

/// The app's tools with the code that runs them.
pub fn app() -> App<'static> {
    App::new("calc", "rivet-calc", "Rivet Calc", env!("CARGO_PKG_VERSION"), INSTRUCTIONS, tools(), call)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_tools::Provider;

    #[test]
    fn answers_about() {
        let r = call("about", &json!({}));
        assert_eq!(r["isError"], false);
        assert_eq!(app().with_switches(rivet_tools::Switches::default()).list()[0]["name"], "calc_about");
    }

    #[test]
    fn calculates() {
        let r = call("calculate", &json!({ "expression": "0.1+0.2" }));
        assert_eq!(r["structuredContent"]["answer"], "0.3");
        assert_eq!(call("calculate", &json!({ "expression": "1/0" }))["isError"], true);
    }
}
