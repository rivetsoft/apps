# Driftpin

A drift pin is the tapered steel pin an ironworker drives through two plates to line their holes
up before the rivet goes in. Driftpin lines a desktop app up with an AI assistant: the app says
what it can do, once, and any assistant that speaks the
[Model Context Protocol](https://modelcontextprotocol.io) can do it, with the person deciding how
far that goes.

The app carries its own tool server. `yourapp mcp` is the same program the person already has,
so there's no second thing to install, nothing left running, and the tools are always the ones
that match the app's version.

> **Pre-release and private for now.** This is 0.1: the API will move and it isn't on crates.io
> yet. Linux and the BSDs. It speaks MCP over standard input and output only, and offers tools
> only (no resources or prompts).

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
  and whether it reads, changes or destroys. The MCP annotations (`readOnlyHint`,
  `destructiveHint`, `idempotentHint`, `openWorldHint`) are worked out from that, and so is the
  list your settings window shows.
- **The person's OK before a change.** A tool that changes something asks first, through the
  assistant's own program (MCP elicitation), with every argument shown: "Let an AI assistant add
  to the shopping list in Pantry?". A tool that destroys something always asks. A tool that only
  reads never does.
- **Three switches the person owns.** AI tools on or off for the app, ask before a change, and
  each tool on or off. They are three keys in a plain `key=value` settings file, read on every
  call, so a switch counts at once.
- **The right command for every install.** A package puts your app in `/usr/bin`, an installer in
  `~/.local/bin`, and an AppImage has no command on the PATH at all. Each app writes down the
  command that runs it when it starts, and `setup` gives the lines for an assistant's settings
  with that command in them.
- **One line for every app.** `yourapp mcp --all` serves the tools of every app in your family
  that has written itself down. Any of the apps can do it, so there is no hub to install and
  nothing that has to be running. Each app still reads its own switches and asks its own
  questions.
- **The other side too.** `client` lists and calls an app's tools from another program, on this
  computer or through a runner of your own (a container, another machine).
- **Small.** One dependency, `serde_json`. No async runtime, no unsafe code, no network.

## How a call goes

| The tool | Ask before a change on (the default) | Off |
| --- | --- | --- |
| Reads | Runs | Runs |
| Changes | Asks first | Runs |
| Destroys | Always asks | Always asks |

An assistant whose program can't ask the person gets a refusal that says so and what to do
instead. A tool that runs but can't do what was asked answers with one sentence saying what
happened, for the assistant to pass on (`refused`).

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

- **It isn't a sandbox.** The switches and questions stop an assistant doing more than the person
  allowed through the tools. They don't contain a tool's own code, and a program that sets
  `DRIFTPIN_ASKED` is trusted to have asked. Anything already running as the person can do what
  the person can.
- **One run per call from a hub.** `mcp --all` starts an app's program for each list and each
  call. That keeps every app stateless and current; it is not built for hundreds of calls a second.
- **Standard input and output only.** No HTTP transport, no resources, no prompts, no sampling.

## License

MIT or Apache-2.0, at your option. Written from the Model Context Protocol's specification, with
no code from another implementation.
