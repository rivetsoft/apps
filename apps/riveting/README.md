# Riveting

<!-- copy:lead -->
**Hire a team. Skip the interviews.** Give each Rivet a name and a job. They keep their own memory, run routines on a schedule and pass work to each other in rooms, and they answer through the AI you already pay for.
<!-- /copy:lead -->

Riveting is the window on your Rivets, and it works like a messaging app. The sidebar lists each Rivet as a chat, with its face (one of the drawn Rivets from the website, in its own color), its title, the last line, the time and what you haven't read yet. Open one to talk with that Rivet alone. When it needs another Rivet, it messages that Rivet on the side: your chat shows one line saying so, which opens to show what they said, and the other Rivet's answer goes back to the one you're talking to. Rooms are group chats you make with several Rivets and a lead, which answers a message that names no one and hands parts on by @name. A board holds everyone's cards, and each Rivet moves its own.

Early alpha, held back from release: build it from source with `cargo build -p riveting`. Rivets answer through the `claude`, `codex`, `grok` or `opencode` command already on the computer, each kept apart from your own MCP servers, plugins, hooks and memory. Each Rivet keeps a memory of its own and each room keeps a shared one, both plain Markdown files you can edit in the window or in Rivet Notes. `riveting say --to NAME MESSAGE` or `--room NAME` does the same in a terminal and prints the board. Preferences, Burrow Bubble pairs the window with your own Burrow and moves your Rivets there, so they keep working while this computer sleeps, and Burrow Bubble's web app reaches them from a phone. A Rivet can have a computer of its own, a Linux container through Podman or Docker, where it runs commands and keeps files, and the Files view shows what's in it. Its tools are listed with the Rivet's integrations in its details, grouped by app, and each can be switched off for that Rivet. A folder shared with it never shows Riveting's own settings. Not there yet: running commands for Rivets that run on a Burrow Bubble server.

## OpenCode and OpenRouter

OpenCode is the provider for models that Claude, Codex and Grok don't offer. It reaches them
through a model service with your own key, and OpenRouter is the service Riveting sets up.

1. Install OpenCode 2.0 or later from [opencode.ai](https://opencode.ai). Riveting treats an
   older one as not installed, because its command line differs.
2. In Preferences, Providers, paste your OpenRouter key under OpenCode. It's kept in your system
   keyring and nowhere else. Test asks OpenRouter whether the key works, which costs nothing.
3. Open Models and turn on the ones you want. The list is OpenRouter's own, fetched with no key,
   with each model's price for a million tokens in and out. Every model is off until you turn it
   on, and the first one you turn on is OpenCode's default.

You pay OpenRouter for what your Rivets use, at its prices. Nothing goes through Rivetsoft, and
Riveting shows no plan usage for OpenCode because there is no plan.

A model marked "Can't call tools" answers in words only. A Rivet with a computer or integrations
won't answer on one, and says so.

OpenCode runs as the other providers do: one process per Rivet, in the Rivet's own folder, with
OpenCode's own tools turned off so the only tools are the Rivet's, none of your OpenCode
settings, plugins or sign-ins, and walled off from the rest of your files. Three things differ:

- OpenCode starts a helper of its own that listens on this computer only (127.0.0.1). Everything
  the helper knows is behind a random password OpenCode makes for each run and gives to that
  Rivet's OpenCode alone, not to the Rivet's tools or anything else, and the rest of the
  walling-off is the same as for the other providers.
- A picture attached to a message isn't sent to the model. The Rivet is told the picture's name,
  as with Codex.
- A Rivet's OpenCode conversation lasts as long as its process. After Riveting restarts, the
  Rivet starts a new one with its memory, which it reads before every answer.

To check the whole path against OpenRouter with your own key, which spends well under a cent on
a paid model and nothing on a free one:

```sh
RIVET_ENGINE_OPENCODE=$(command -v opencode) OPENROUTER_API_KEY=YOUR_KEY \
  RIVET_ENGINE_LIVE_MODEL=openrouter/MAKER/MODEL \
  cargo test -p rivet-engine --test opencode_real live -- --ignored --nocapture
```

To check the board against a real engine, which asks a Rivet once to give a card a priority and a
due date and to raise a Needs you card with its question, and spends a little of your plan:

```sh
cargo test -p rivet-team --test board_real live -- --ignored --nocapture
```

It uses `claude`, `codex` or `grok`, the first one installed, with your own sign-in.
`RIVET_TEAM_LIVE_ENGINE=codex` names one, and `RIVET_TEAM_LIVE_MODEL` a model. It prints what
the engine wrote, and keeps nothing: the desk is a sample in memory.
