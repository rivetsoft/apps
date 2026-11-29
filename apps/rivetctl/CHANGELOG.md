# Changelog

## Unreleased

- **Softcore, the compositor**, is in the list under Desktop. `rivetctl install softcore`
  installs or updates it and puts it on the login screen, saying why before sudo asks for your
  password. When the password isn't given, it says Softcore won't show at login yet and that
  installing again tries again. `rivetctl remove softcore` takes it off the login screen too. If
  libraries it needs are missing, it names them and installs nothing. The MCP tools do the same,
  through the desktop's password window.
- **rivetctl, a new program**: install, update and remove the Rivet apps from the terminal. Run
  it on its own for a full-screen list of every app by category, with what's installed and
  what the stable, alpha and edge channels offer, and each install's progress.
- Commands for scripts: `list`, `install`, `update`, `remove`, `channel` and `doctor`, with
  `--json` for their output.
- Give one app a channel of its own with `rivetctl channel notes edge`. Rivet Welcome follows it
  too, and doesn't move that app back.
- `rivetctl build fetch@main` builds an app from source at a branch, tag or commit and installs
  it.
- `rivetctl doctor` says what's missing for the apps to run here, such as libmpv for Rivet
  Cinema, and what to install.
- `rivetctl mcp` lets an AI assistant see the apps and install, update or remove them. It asks
  for a confirmation before anything changes.
