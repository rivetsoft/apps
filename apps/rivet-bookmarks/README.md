# Rivet Bookmarks

<!-- copy:lead -->
**Finally use the bookmarks you saved.** Your bookmarks in groups, and a start page made from them for your browser's home page, in your desktop's colors, with a search box over your links. Imports the bookmarks file any browser exports.
<!-- /copy:lead -->

**Early alpha**, held back from release: build it from source. Not there yet: a browser
extension.

![Rivet Bookmarks with its groups of links](../../docs/screenshots/rivet-bookmarks-wide.png)

- **Groups of links.** Each link has a name, an address, a line under it, tags and an icon. Drag
  links and group headings to put them in order, or a link onto another group to move it. Typing
  in the search field narrows the page; Ctrl+P is the quick panel over every link.
- **Icons.** A link shows its site's own icon, fetched in the background, or a picture you choose.
- **Opens in your browser.** Double-click a link, or press Enter, and it opens in your default
  browser, the one your desktop opens web addresses with. The same goes for the start page, the
  panel and the launcher.
- **The start page.** `rivet-bookmarks serve` is a small web server on this computer only, at
  `http://127.0.0.1:7718/`. Preferences, Start page, runs it whenever you're logged in. The page
  follows your desktop's colors and style (Modern or Retro) and Rivet Shell's wallpaper, and
  loads nothing from other sites: icons come from Rivet Bookmarks. Typing filters your links;
  Enter searches the web (DuckDuckGo unless you choose another).
- **Your browser's home page.** Preferences, Browsers, sets it (Use as Home Page beside each browser) for Firefox, LibreWolf,
  Waterfox, Floorp and Zen, and for Chromium, Chrome, Brave, Vivaldi and Edge. What they had
  before is kept and put back when you turn it off. Chromium's family needs the browser closed
  to change it, and every browser needs closing to turn it off. Any other browser: set its home
  page to the address above.
- **Browsers' bookmarks.** Import a bookmarks file any browser exports, and export yours as one.
- **On Rivet Shell's panel.** Turn on the Bookmarks plugin in Rivet Shell's Settings, Plugins: a
  panel item whose menu has your groups, each opening to its links, and every link in the
  launcher under `@bookmarks`. Rivet Shell is optional; everything else works without it.
- **Sync with Burrow Bubble.** Preferences, Burrow Bubble pairs this computer with your own
  Burrow Bubble server. Turn on Sync bookmarks and they stay the same on every paired computer
  and in the server's web app. Sync is off until you turn it on.

```sh
cargo run -p rivet-bookmarks                  # the window
rivet-bookmarks serve                         # the start page, until stopped
rivet-bookmarks service on                    # the start page whenever you're logged in
rivet-bookmarks service status                # running, stopped or failed, and why
rivet-bookmarks service restart               # start it again (also start, stop, off)
rivet-bookmarks homepage on                   # every browser found opens the start page
rivet-bookmarks import bookmarks.html         # from a browser's exported bookmarks
rivet-bookmarks export bookmarks.html         # for a browser to import
rivet-bookmarks open docs                     # open the first bookmark matching "docs"
rivet-bookmarks mcp                           # tools for AI assistants, no window
utilities/rivet-dev install bookmarks         # into ~/.local/bin and the app launcher
```

The start page's service needs that installed copy: a build run from `target/` doesn't add it.

`rivet-bookmarks mcp` is a tool server for AI assistants (MCP, over standard input and output):
list the groups, list a group's links, and add a link. It opens no window, so it works with no
display. A group Burrow Bubble keeps from AI is left out.

The bookmarks are `~/.local/share/rivet-bookmarks/bookmarks`, a file you can edit by hand:

```ini
[Work]
icon=🔧

link=Tickets
url=https://tickets.example.com
note=Support queue
tags=internal, daily
favorite=no
```

The settings are `~/.config/rivet-bookmarks/settings` (`port=`, `search=` with `%s` for the
words, `title=`, `wallpaper=`, `new_tab=`, `favorites_first=`, `style=`), and site icons are kept
in `~/.cache/rivet-bookmarks/icons`.

**Why port 7718.** It's below the range Linux hands out for outgoing connections (32768 and up),
so nothing takes it by chance; no service is listed for it; and it's clear of the ports development
servers use (3000, Astro's 4321 and up, Vite's 5173, 8000 and 8080). Change it in Preferences if something else uses it.

**Safety.** The server listens on 127.0.0.1 only, answers only GET, and only to requests addressed to
this computer (`127.0.0.1`, `localhost` or a `.local` name a local proxy forwards, such as an
Apache site for `start.local`), so another web page can't read your bookmarks through it. The
page's own policy blocks anything it might load from elsewhere.

Checks: `rivet-bookmarks --screenshot out.png` draws sample bookmarks, never yours.
`RIVET_BOOKMARKS_SCENE` picks what it shows: `empty`, `edit`, `quick`, `search`, `prefs` or
`drag`. `RIVET_BOOKMARKS_THEME=light` or `dark` fixes the theme, and `RIVET_STYLE=retro` draws
it in the Retro style.
