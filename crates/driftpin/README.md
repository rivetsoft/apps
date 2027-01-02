# Driftpin

> [!WARNING]
> **Work in progress.** We're building this in the open. It isn't finished, the API will change without notice, and it isn't on crates.io yet. Try it, but please don't depend on it yet.
>
> Linux. CI type checks it for FreeBSD but runs nothing there, and the other BSDs are untested. It speaks MCP over standard input and output only, and offers tools only (no resources or prompts).

A drift pin is the tapered steel pin an ironworker drives through two plates to line up their
holes before the rivet goes in. Driftpin lines up your app with an AI assistant: your app says
what it can do, and any assistant that speaks the
[Model Context Protocol](https://modelcontextprotocol.io) (MCP) can use it.

The app carries its own tool server. `yourapp mcp` is the same program the person already has,
so there's no second thing to install, nothing left running, and the tools are always the ones
that match the app's version.

```rust
use driftpin::{App, Tool, answer, refused};
use serde_json::json;

fn main() {
    let item = json!({ "type": "object", "properties": { "item": { "type": "string" } }, "required": ["item"] });
    let none = json!({ "type": "object", "properties": {} });
    let tools = vec![
        Tool::reads("list_items", "List the shopping list", "Everything on the shopping list.", none.clone()),
        Tool::changes("add_item", "Add to the shopping list", "Add one thing to the shopping list.", item),
        Tool::destroys("clear_list", "Clear the shopping list", "Take everything off the shopping list.", none),
    ];
    let app: App = App::new("pantry", "pantry", "Pantry", "1.0.0", "Tools for Pantry, a shopping list.", tools, |tool, args| match tool {
        "list_items" => answer("oat milk\neggs", json!({ "items": ["oat milk", "eggs"] })),
        "add_item" => answer(format!("Added {}.", args["item"]), json!({})),
        "clear_list" => answer("Cleared.", json!({})),
        other => refused(format!("There's no tool called {other}.")),
    });
    if std::env::args().nth(1).as_deref() == Some("mcp") {
        app.serve();
    }
}
```

```sh
claude mcp add pantry -- pantry mcp
```

## What you get

- **One declaration per tool.** A name, a title, a description, the JSON schema of its arguments,
  and whether it reads, reads something private, changes something or destroys something. The MCP
  annotations (`readOnlyHint`, `destructiveHint`, `idempotentHint`, `openWorldHint`) are worked out
  from that, and so is the list your settings window shows.
- **The person's OK before a change.** A tool that changes something asks first, through the
  assistant's own program (MCP elicitation), with every argument shown: "Let an AI assistant add
  to the shopping list in Pantry?". A tool that destroys something always asks. A tool that only
  reads never does, unless you say that what it reads can be private.
- **What people can switch off.** People using your app can turn off all of its AI tools, turn off
  single tools, or turn off the question before a change or a private read. These settings are
  three lines in a plain text file. The app reads them on every call, so a change takes effect
  right away.
- **Setup lines that match the install.** `setup` writes the lines an assistant's settings need,
  with the right command for this copy of the app, whether it came from a package, a link in
  `~/.local/bin` or an AppImage.
- **One setup for all your apps.** If you make several apps, `yourapp mcp --all` gives an
  assistant the tools of each one that has been run at least once. Any of the apps can do it, so
  there is no hub to install and nothing that has to be running. Each app still follows its own
  switches and asks its own questions.
- **A client for your own programs.** With `client`, another program can list an app's tools and
  call them, on this computer or through a runner of your own (a container, another machine).
- **One dependency.** Driftpin needs only `serde_json`. It has no async runtime, no unsafe code
  and no network access.

## When the assistant has to ask

Whether the person is asked depends on what the tool does and on their own setting.

| The tool | Ask first on (the default) | Ask first off |
| --- | --- | --- |
| Reads | Runs | Runs |
| Reads something private | Asks first | Runs |
| Changes | Asks first | Runs |
| Destroys | Always asks | Always asks |

Some tools change nothing but can still show a password or a key, such as one that reads a
terminal or the clipboard. Declare those with `Tool::reads_private`, so the person is asked first.
MCP has no annotation for that, so assistants are still told the tool is read-only, and
`driftpin/private` in its `_meta` tells a program built on Driftpin to ask.

When a tool has to ask and the assistant's program has no way to do that, the call is refused. The
answer tells the assistant why and what to do instead. A tool that runs but can't do what was
asked answers with one sentence saying what happened, for the assistant to pass on (`refused`).

## The switches

```
ai_tools=true
ai_tools_ask=true
ai_tools_off=pantry_clear_list
```

By default they are in `~/.config/PROGRAM/settings`, with every other line of that file left as
it was. An app with a settings type of its own implements `Keys` for it and uses
`Switches::from_file` and `Switches::store`; a suite of apps with its own rules implements
`Family`.

## Where each app is

When an app starts (`App::announce`, and every `mcp` run), it writes
`~/.local/share/FAMILY/apps/ID.json`: the command that runs it, its version and its tools.

| Installed as | The command written down |
| --- | --- |
| A package, or an image that ships it | Its place on the PATH: `/usr/bin/pantry` |
| An installer's link in `~/.local/bin` | The link, which stays when an update swaps what it points at |
| An AppImage | The AppImage file (`$APPIMAGE`), when the program really is inside it |
| A build in a cargo `target` folder | Not written: a build you're working on isn't offered to assistants |

An entry whose command is gone (an AppImage that was deleted, an app that was removed) is not
offered, and the next app to start removes it.

## The example

[`examples/pantry`](examples/pantry) is a shopping list in a text file with three tools.

```sh
cargo run -p pantry -- add oat milk
cargo run -p pantry -- setup          # the lines for an assistant's settings
examples/pantry/demo.sh               # the tools by hand, as CI runs them
```

Its tests list and call the tools through `client`, answer the question an assistant's program
would show, run two apps through `mcp --all`, and check the command for an AppImage.

## Limits

- **It isn't a sandbox.** The switches and questions cover what an assistant does through your
  app's tools. They don't contain a tool's own code, and anything already running as the person
  can do what the person can. A program that sets `DRIFTPIN_ASKED` is trusted to have asked.
- **Driftpin goes by what you declare.** If you mark a tool that deletes things as one that only
  reads, it won't ask.
- **`mcp --all` isn't built for heavy traffic.** It starts an app's program for each list and each
  call, so it won't suit hundreds of calls a second.
- **It works over standard input and output only.** It doesn't support HTTP, resources, prompts or
  sampling.

## License

MIT or Apache-2.0, at your option. Written from the Model Context Protocol's specification, with
no code from another implementation.
