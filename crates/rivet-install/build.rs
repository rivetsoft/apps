//! The built-in catalog's icons: each icon file `catalog.json` names, from its app's `data/`
//! folder, compiled in as text by its file name (catalog::builtin_icon).

use std::path::PathBuf;

fn main() {
    let here = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let catalog = here.join("catalog.json");
    // Most are in apps/; Rivet Icons and Rivet Cursors are beside their crates.
    let apps = [here.join("../../apps"), here.join("..")];
    println!("cargo:rerun-if-changed={}", catalog.display());
    let text = std::fs::read_to_string(&catalog).expect("crates/rivet-install/catalog.json (rivet-build catalog writes it)");
    // The icons' names: the last part of each "url" ending in .svg.
    let mut names: Vec<String> = text.split('"').filter(|s| s.starts_with("https://") && s.ends_with(".svg")).filter_map(|u| u.rsplit('/').next()).map(String::from).collect();
    names.sort();
    names.dedup();
    let mut out = String::from("pub static ICONS: &[(&str, &str)] = &[\n");
    for name in names {
        let found = apps.iter().flat_map(|dir| std::fs::read_dir(dir).into_iter().flatten().flatten()).map(|d| d.path().join("data").join(&name)).find(|p| p.is_file());
        let Some(path) = found else { panic!("the built-in catalog names {name}, and no app has it in data/") };
        println!("cargo:rerun-if-changed={}", path.display());
        // From this crate's folder, so it names the checkout compiling, not the one this ran in.
        let path = format!("/{}", path.strip_prefix(&here).unwrap().display());
        out += &format!("    ({name:?}, include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), {path:?}))),\n");
    }
    out += "];\n";
    let dest = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("builtin_icons.rs");
    std::fs::write(dest, out).unwrap();
}
