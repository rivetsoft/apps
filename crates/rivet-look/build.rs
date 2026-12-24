//! Rivet's icon set (icons/): one `Icon` per source in icons/symbolic, listed in icons/index.tsv,
//! with its name, group, label and the built-in keys it replaces. Every source must be listed and
//! every listed name must have a source.
//!
//! This folder is read from the environment when the script runs, never with `env!`: Cargo can run
//! a script another checkout compiled into the same target folder, and it would list that
//! checkout's icons.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// A line of the index: name, group, label, aliases and flags.
type Row = (String, String, String, Vec<String>, Vec<String>);

fn camel(name: &str) -> String {
    name.split('-').map(|w| w[..1].to_uppercase() + &w[1..]).collect()
}

fn main() {
    let dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("icons");
    // The folder catches an icon added or changed. Each listed icon is named as well, so one this
    // checkout lacks reruns the script even when the folder is older than its last run.
    println!("cargo:rerun-if-changed=icons");
    println!("cargo:rerun-if-changed=icons/index.tsv");
    let index = std::fs::read_to_string(dir.join("index.tsv")).expect("icons/index.tsv");
    let mut rows: Vec<Row> = Vec::new();
    for line in index.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
        let f: Vec<&str> = line.split('\t').collect();
        assert!(f.len() >= 3, "icons/index.tsv: {line:?} needs a name, a group and a label");
        let aliases: Vec<&str> = f.get(3).map(|a| a.split(',').map(str::trim).filter(|a| !a.is_empty()).collect()).unwrap_or_default();
        assert!(dir.join("symbolic").join(format!("{}.svg", f[0])).is_file(), "icons/index.tsv lists {}, which has no icons/symbolic/{}.svg", f[0], f[0]);
        println!("cargo:rerun-if-changed=icons/symbolic/{}.svg", f[0]);
        let flags: Vec<String> = f.get(4).map(|a| a.split(',').map(str::trim).filter(|a| !a.is_empty()).map(str::to_string).collect()).unwrap_or_default();
        for flag in &flags {
            assert!(flag == "dense" || flag == "fine", "icons/index.tsv: {} has the unknown flag {flag:?}", f[0]);
        }
        rows.push((f[0].to_string(), f[1].to_string(), f[2].to_string(), aliases.iter().map(|s| s.to_string()).collect::<Vec<_>>(), flags));
    }
    for e in std::fs::read_dir(dir.join("symbolic")).expect("icons/symbolic") {
        let p = e.unwrap().path();
        let name = p.file_stem().unwrap().to_string_lossy().to_string();
        assert!(rows.iter().any(|r| r.0 == name), "icons/symbolic/{name}.svg isn't listed in icons/index.tsv");
    }
    let mut out = String::new();
    out.push_str("/// One of Rivet's icons, drawn from its source in crates/rivet-look/icons.\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]\npub enum Icon {\n");
    for r in &rows {
        writeln!(out, "    {},", camel(&r.0)).unwrap();
    }
    out.push_str("}\n\nimpl Icon {\n");
    writeln!(out, "    /// Every icon, in the index's order.\n    pub const ALL: [Icon; {}] = [{}];", rows.len(), rows.iter().map(|r| format!("Icon::{}", camel(&r.0))).collect::<Vec<_>>().join(", ")).unwrap();
    let arm = |f: &dyn Fn(&Row) -> String| rows.iter().map(|r| format!("            Icon::{} => {},\n", camel(&r.0), f(r))).collect::<String>();
    write!(out, "\n    /// Its name: the source's file name, and what the gallery shows.\n    pub fn name(self) -> &'static str {{\n        match self {{\n{}        }}\n    }}\n", arm(&|r| format!("{:?}", r.0))).unwrap();
    write!(out, "\n    /// The inventory group it belongs to.\n    pub fn group(self) -> &'static str {{\n        match self {{\n{}        }}\n    }}\n", arm(&|r| format!("{:?}", r.1))).unwrap();
    write!(out, "\n    /// What a screen reader calls it.\n    pub fn label(self) -> &'static str {{\n        match self {{\n{}        }}\n    }}\n", arm(&|r| format!("{:?}", r.2))).unwrap();
    write!(out, "\n    /// The built-in icon keys it stands in for.\n    pub fn aliases(self) -> &'static [&'static str] {{\n        match self {{\n{}        }}\n    }}\n", arm(&|r| format!("&[{}]", r.3.iter().map(|a| format!("{a:?}")).collect::<Vec<_>>().join(", ")))).unwrap();
    write!(out, "\n    /// Whether its lines are close together (List, Columns), which a small shadow would fill in.\n    pub fn dense(self) -> bool {{\n        match self {{\n{}        }}\n    }}\n", arm(&|r| format!("{}", r.4.iter().any(|f| f == "dense")))).unwrap();
    write!(out, "\n    /// Whether its parts are too close for Retro's line at 16 px, which draws it finer.\n    pub fn fine(self) -> bool {{\n        match self {{\n{}        }}\n    }}\n", arm(&|r| format!("{}", r.4.iter().any(|f| f == "fine")))).unwrap();
    write!(out, "\n    /// Its source SVG.\n    pub fn source(self) -> &'static str {{\n        match self {{\n{}        }}\n    }}\n", arm(&|r| format!("include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/icons/symbolic/{}.svg\"))", r.0))).unwrap();
    out.push_str("}\n");
    std::fs::write(Path::new(&std::env::var("OUT_DIR").unwrap()).join("icon_set.rs"), out).unwrap();
}
