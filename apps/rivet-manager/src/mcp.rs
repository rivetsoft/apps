//! `rivet-manager mcp`: Rivet Manager's tools for AI assistants, declared and run by
//! rivet-install ([rivet_install::tools]), where rivet-tui has the same ones (docs/app-tools.md).

use rivet_install::tools;
use rivet_tools::App;

const INSTRUCTIONS: &str = "Tools for Rivet Manager, which installs and updates Rivetsoft's apps and their plugins on this computer. Use list_apps or app_status to see what is installed and what each channel offers. Apps are installed for this user alone, in ~/.local/bin, and a download can take a minute. An app kept at a version is never updated until pin_app lets it go. Plugins add to Rivet Notes, Edit and Files; they're off until turned on, and one that's on runs as the person. The person is asked before anything changes, and removing always asks.";

pub fn app() -> App<'static> {
    App::new("manager", "rivet-manager", "Rivet Manager", env!("CARGO_PKG_VERSION"), INSTRUCTIONS, tools::manager_tools(), tools::run)
}
