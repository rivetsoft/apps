# Changelog

## Unreleased

- **Rivets start with nothing of yours.** A Rivet answering through codex or grok no longer loads your own MCP servers, plugins, hooks or memory: plugins you installed for Claude are left off too. Each Rivet gets a folder of its own for its engine, including its conversations, and shares only your sign-in, which stays one file in your own folder. Claude already worked this way.
- **`riveting say` is easier to read.** Each answer starts with the Rivet's name, and what it thought is left out unless you add `--reasoning`, which prints it on a line of its own first.
- **Rivets answer.** Write in the room and the Rivet you name with @, or the lead, replies through the claude, codex or grok command you already have, chosen by its model. Its soul and title shape how it answers. Replies appear as they're written or once finished, for every Rivet or one at a time, and a line above an answer opens what it thought on the way. If an engine needs a token, a form asks for it and the token is never saved; if the command isn't installed, Riveting says which one to install. A name after @ that isn't one of your Rivets is pointed out in the room instead of going to someone else. Rivets can't run commands or change files yet: when an engine asks to, it is told no.
- **Rivets have faces.** Each Rivet is the mascot in a pose of its own, in its own color, in the sidebar, the room and on the board.
- **Looks like the other Rivet apps.** A toolbar with Room and Tasks side by side, the menu, and buttons for the selected Rivet. Modern and Retro, light and dark, follow your desktop the way Mail and Notes do.
- **The task board has columns:** To do, Working, Needs you and Done.
- **Preferences for each Rivet.** Change the selected Rivet's name, title, soul and model, or make it the lead, in Preferences (Ctrl+,). About Riveting is there too.
- **First window, early alpha.** A sidebar lists your Rivets, with a name, a title and a face. Open the room they share, including one Rivet answering another, or switch to the task board. Add a Rivet, archive one, and mark a lead.
