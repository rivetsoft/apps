//! Compiles in every mark in `icons/`, so a catalog entry gets one by naming a file there.

use std::{env, fs, path::Path};

fn main() {
    let dir = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("icons");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut names: Vec<String> = fs::read_dir(&dir).unwrap().filter_map(|e| e.ok()?.file_name().into_string().ok()).filter_map(|n| n.strip_suffix(".svg").map(str::to_string)).collect();
    names.sort();
    for n in &names {
        println!("cargo:rerun-if-changed={}", dir.join(format!("{n}.svg")).display());
    }
    // Not the folder's full path: that would name the checkout this ran in, not the one compiling.
    let rows: String = names.iter().map(|n| format!("    ({n:?}, include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), {:?}))),\n", format!("/icons/{n}.svg"))).collect();
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("icons.rs"), format!("pub const ICONS: &[(&str, &str)] = &[\n{rows}];\n")).unwrap();
}
