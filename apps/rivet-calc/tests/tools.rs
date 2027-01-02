//! Rivet Calc's tools through the built program: listed and called as a controller does
//! (`rivet_tools::client`), served with every app's as `rivet-calc mcp --all`, and written in
//! the registry by a copy that is installed.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use rivet_tools::client::{self, Client, Local, Ran, Runner, Target};
use rivet_tools::registry::{Entry, Install, Registry};
use serde_json::{Value, json};

const CALC: &str = env!("CARGO_BIN_EXE_rivet-calc");
const ME: Client = Client { name: "check", version: "1" };
const LIMIT: Duration = Duration::from_secs(30);

/// The folders of a throwaway home, as environment variables.
fn home(dir: &Path) -> Vec<(String, String)> {
    let p = |s: &str| dir.join(s).to_str().unwrap().to_string();
    vec![("HOME".into(), p("")), ("XDG_CONFIG_HOME".into(), p("config")), ("XDG_DATA_HOME".into(), p("data")), ("XDG_STATE_HOME".into(), p("state")), ("XDG_CACHE_HOME".into(), p("cache"))]
}

/// [Local], in a throwaway home.
struct InHome(Vec<(String, String)>);

impl Runner for InHome {
    fn run(&self, argv: &[&str], input: &[u8], env: &[(String, String)], limit: Duration) -> Result<Ran, String> {
        let env: Vec<(String, String)> = self.0.iter().chain(env).cloned().collect();
        Local.run(argv, input, &env, limit)
    }
}

#[test]
fn a_controller_lists_and_calls_the_tools() {
    let dir = rivet_app::test::TempDir::new("calc-tools");
    let run = InHome(home(dir.path()));
    let calc = Target { id: "calc", program: CALC, name: "Rivet Calc" };
    let tools = client::list(&run, &calc, ME, LIMIT).expect("rivet-calc mcp lists its tools");
    let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["calc_about", "calc_calculate"]);
    let r = client::call(&run, &calc, "calculate", json!({ "expression": "0.1+0.2" }), false, ME, LIMIT).unwrap();
    assert_eq!(r["structuredContent"]["answer"], "0.3");
}

#[test]
fn one_app_serves_every_apps_tools_and_an_installed_copy_is_in_the_registry() {
    let dir = rivet_app::test::TempDir::new("calc-all");
    let env = home(dir.path());
    // An installed copy, outside the build's folder: it writes itself down when its tools run.
    let installed = dir.path().join("usr/bin/rivet-calc");
    std::fs::create_dir_all(installed.parent().unwrap()).unwrap();
    // Copied by a program of its own: a file this process wrote can still be open in a child the
    // other test is starting, and then it can't be run ("Text file busy").
    assert!(Command::new("cp").arg(CALC).arg(&installed).status().unwrap().success());
    let list = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" });
    let init = json!({ "jsonrpc": "2.0", "id": 0, "method": "initialize", "params": { "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "check", "version": "1" } } });
    let call = json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": { "name": "calc_calculate", "arguments": { "expression": "6*7" } } });
    let mut child = Command::new(&installed).args(["mcp", "--all"]).envs(env.iter().cloned()).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(format!("{init}\n{list}\n{call}\n").as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    let r: Vec<Value> = String::from_utf8(out.stdout).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(r[0]["result"]["serverInfo"]["title"], "Rivetsoft apps");
    let names: Vec<&str> = r[1]["result"]["tools"].as_array().unwrap().iter().filter_map(|t| t["name"].as_str()).filter(|n| n.starts_with("calc_")).collect();
    assert_eq!(names, ["calc_about", "calc_calculate"]);
    assert_eq!(r[2]["result"]["structuredContent"]["answer"], "42");
    let entry: Entry = Registry::at(dir.path().join("data/rivet-tools/apps")).entry("calc").expect("the installed copy is in the registry");
    assert_eq!((entry.command.as_str(), entry.install, entry.program.as_str()), (installed.to_str().unwrap(), Install::User, "rivet-calc"));
    assert_eq!(entry.tools.iter().map(|t| t["name"].as_str().unwrap()).collect::<Vec<_>>(), ["calc_about", "calc_calculate"]);
}
