//! Command-line help.

use rivet_i18n::t;

/// The options and their message ids, in the order the help lists them.
const OPTIONS: &[(&str, &str)] = &[
    ("-h, --help", "cli-opt-help"),
    ("-V, --version", "cli-opt-version"),
    ("    --home", "cli-opt-home"),
    ("    --view MODE", "cli-opt-view"),
    ("    --tree", "cli-opt-tree"),
    ("    --hide-menubar", "cli-opt-hide-menubar"),
    ("    --decorations", "cli-opt-decorations"),
    ("    --no-decorations", "cli-opt-no-decorations"),
    ("    --csd", "cli-opt-csd"),
    ("    --screenshot FILE.png", "cli-opt-screenshot"),
    ("    --measure SECS", "cli-opt-measure"),
    ("    --bench [FOLDER...]", "cli-opt-bench"),
    ("    --export-icons [DIR]", "cli-opt-export-icons"),
    ("    --install-desktop-entry", "cli-opt-install-desktop-entry"),
    ("    --file-picker on|off|status", "cli-opt-file-picker"),
    ("    --portal", "cli-opt-portal"),
    ("    --pick", "cli-opt-pick"),
];

pub fn usage() -> String {
    let mut out = t!("cli-help", version = env!("CARGO_PKG_VERSION"));
    out.push_str("\n\n");
    out.push_str(t!("cli-options"));
    out.push('\n');
    let col = 30;
    for (flag, id) in OPTIONS {
        let words = crate::I18N.get(id).unwrap_or(id);
        let mut lines = words.lines();
        let first = lines.next().unwrap_or("");
        let flag = format!("  {flag}");
        if flag.chars().count() < col {
            out.push_str(&format!("{flag:<col$}{first}\n"));
        } else {
            out.push_str(&format!("{flag}\n{:col$}{first}\n", ""));
        }
        for l in lines {
            out.push_str(&format!("{:col$}{l}\n", ""));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_lists_every_option() {
        let help = usage();
        for flag in [
            "-h",
            "--help",
            "-V",
            "--version",
            "--home",
            "--view",
            "--tree",
            "--hide-menubar",
            "--decorations",
            "--no-decorations",
            "--csd",
            "--screenshot",
            "--measure",
            "--bench",
            "--export-icons",
            "--install-desktop-entry",
            "--file-picker",
            "--portal",
            "--pick",
            "rivet-files mcp",
        ] {
            assert!(help.contains(flag), "help omits {flag}");
        }
        assert!(help.contains("default 15"));
        assert!(help.contains(env!("CARGO_PKG_VERSION")));
    }

    #[test]
    fn readme_stays_in_sync_with_help() {
        let readme = include_str!("../README.md");
        assert!(readme.contains("The file manager your friends will want."), "tagline has a double space or changed");
        assert!(!readme.contains("The  file"));
        for flag in [
            "--help",
            "--version",
            "--home",
            "--view",
            "--tree",
            "--hide-menubar",
            "--decorations",
            "--no-decorations",
            "--csd",
            "--screenshot",
            "--measure",
            "--bench",
            "--export-icons",
            "--install-desktop-entry",
            "--file-picker",
            "--portal",
            "--pick",
            "rivet-files mcp",
        ] {
            assert!(readme.contains(flag), "README omits {flag}");
        }
        assert!(readme.contains("libxkbcommon-x11-0"));
        assert!(readme.contains("libxcb-xkb1"));
        assert!(readme.contains("libxkbcommon0"));
        for word in ["Behaviour", "organise", "Customise", "Maximise", "colour", "cancelled", "maximise"] {
            assert!(!readme.contains(word), "README contains {word}");
        }
        let changes = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/changes")).into_iter().flatten().flatten().map(|e| std::fs::read_to_string(e.path()).unwrap_or_default());
        for (label, text) in [("CHANGELOG", include_str!("../CHANGELOG.md").to_string()), ("desktop entry", include_str!("../data/rivet-files.desktop").to_string())].into_iter().chain(changes.map(|t| ("changes/ fragment", t))) {
            for word in ["Behaviour", "organise", "Customise", "Maximise", "colour", "cancelled", "maximise", "recoloured", "Customisable"] {
                assert!(!text.contains(word), "{label} contains {word}");
            }
        }
    }
}
