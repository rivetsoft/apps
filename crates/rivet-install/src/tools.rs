//! rivet-tui's own tools for AI assistants, declared here so that `rivet-tui mcp` serves them and
//! Rivet Manager's AI Tools page lists them from one list (docs/app-tools.md). Their switches are
//! in Rivet Manager's settings file ([crate::channel::settings_path]).

use rivet_tools::Tool;
use serde_json::json;

/// rivet-tui's own tools, as `rivet-tui mcp` serves them and Rivet Manager's AI Tools page lists them.
pub fn tools() -> Vec<Tool> {
    let app = json!({ "type": "string", "description": "The app: files, notes, edit, terminal, ftp, fetch… (list_apps has every id)" });
    let held = json!({ "type": "boolean", "description": "Include the apps held back from release", "default": false });
    let plugin = json!({ "type": "string", "description": "The plugin's id, such as case (list_plugins has every id)" });
    let confirm = json!({ "type": "boolean", "description": "true to go ahead. Without it, nothing changes and the answer says what would happen" });
    vec![
        Tool::reads("list_apps", "List Rivetsoft's apps", "Each of Rivetsoft's apps, with what is installed and the version each channel (stable, alpha, edge) offers, and which have updates.", json!({ "type": "object", "properties": { "held": held }, "additionalProperties": false })).open_world(),
        Tool::reads("app_status", "One app's status", "One Rivetsoft app: what is installed and where, its channel, what each channel offers and whether there is an update.", json!({ "type": "object", "properties": { "app": app, "held": held }, "required": ["app"], "additionalProperties": false }))
            .open_world(),
        Tool::changes(
            "install_app",
            "Install an app",
            "Install a Rivetsoft app from its release, or update it if it is installed. With channel, the app follows that channel from now on. Installing Softcore also adds it to the login screen, which asks the person for their password. Needs confirm: true to change anything.",
            json!({
                "type": "object",
                "properties": {
                    "app": app,
                    "channel": { "type": "string", "enum": ["stable", "alpha", "edge"], "description": "The channel to install from; the app keeps it" },
                    "held": held,
                    "confirm": confirm,
                },
                "required": ["app"],
                "additionalProperties": false,
            }),
        )
        .idempotent()
        .open_world(),
        Tool::changes(
            "update_apps",
            "Install updates",
            "Install the updates of one Rivetsoft app, or of every app when app is left out. Needs confirm: true to change anything.",
            json!({ "type": "object", "properties": { "app": app, "held": held, "confirm": confirm }, "additionalProperties": false }),
        )
        .idempotent()
        .open_world(),
        Tool::changes(
            "pin_app",
            "Keep an app at a version",
            "Keep a Rivetsoft app at the version it has, or at version (installed first when it isn't the one here), so updates leave it alone; with unpin: true, let it update again. Needs confirm: true to change anything.",
            json!({
                "type": "object",
                "properties": {
                    "app": app,
                    "version": { "type": "string", "description": "The version to keep it at, such as 0.6.0; left out, the one installed" },
                    "unpin": { "type": "boolean", "description": "true to let the app update again", "default": false },
                    "held": held,
                    "confirm": confirm,
                },
                "required": ["app"],
                "additionalProperties": false,
            }),
        )
        .idempotent()
        .open_world(),
        Tool::destroys(
            "remove_app",
            "Remove an app",
            "Remove a Rivetsoft app this computer's user installed: its program, launcher entry and icons. Its settings and documents stay. Removing Softcore also takes it off the login screen, which asks the person for their password. Needs confirm: true to change anything.",
            json!({ "type": "object", "properties": { "app": app, "held": held, "confirm": confirm }, "required": ["app"], "additionalProperties": false }),
        )
        .idempotent(),
        Tool::reads(
            "list_plugins",
            "List plugins",
            "The plugins for Rivet Notes, Rivet Edit and Rivet Files: the ones installed or that come with an app, and the ones in the plugin list, with the apps each adds to, its version, whether it is on and whether there is an update.",
            json!({ "type": "object", "properties": {}, "additionalProperties": false }),
        )
        .open_world(),
        Tool::changes(
            "install_plugin",
            "Install a plugin",
            "Install a plugin from the plugin list, or update it if it is installed. It stays off until turned on with turn_plugin. Needs confirm: true to change anything.",
            json!({ "type": "object", "properties": { "plugin": plugin, "confirm": confirm }, "required": ["plugin"], "additionalProperties": false }),
        )
        .idempotent()
        .open_world(),
        Tool::changes(
            "turn_plugin",
            "Turn a plugin on or off",
            "Turn an installed plugin on or off, in every app it adds to. A plugin that is on runs as the person and sees what its permissions name. Needs confirm: true to change anything.",
            json!({ "type": "object", "properties": { "plugin": plugin, "on": { "type": "boolean", "description": "true to turn it on, false to turn it off" }, "confirm": confirm }, "required": ["plugin", "on"], "additionalProperties": false }),
        )
        .idempotent(),
        Tool::destroys("remove_plugin", "Remove a plugin", "Remove a plugin the person installed. Its settings stay. Needs confirm: true to change anything.", json!({ "type": "object", "properties": { "plugin": plugin, "confirm": confirm }, "required": ["plugin"], "additionalProperties": false }))
            .idempotent(),
        Tool::reads(
            "doctor",
            "Check this computer",
            "For each installed Rivetsoft app, the programs and libraries it does without here (such as libmpv for Rivet Cinema) and what each adds, plus PATH, the login screen, the file picker and the tray, each with the install command for this system or what to do.",
            json!({ "type": "object", "properties": {}, "additionalProperties": false }),
        ),
    ]
}
