# Rivet Vice

<!-- copy:lead -->
**Grab the one file you wanted. Leave the rest zipped.** Open an archive and walk through it folder by folder. Take out all of it or only what you picked, and make new ones: zip, tar and 7z.
<!-- /copy:lead -->

**Alpha**: its releases are pre-releases
([every version](https://rivetsoft.org/releases/?app=vice)).

![Rivet Vice inside a trip archive, with folders of photos, maps and notes](../../docs/screenshots/rivet-vice-wide.png)

```sh
cargo build -p rivet-vice
target/debug/rivet-vice Photos.zip
utilities/rivet-dev install vice                  # into ~/.local/bin and the app launcher
```

## What it does

- **Opens** zip, jar, tar (gz, xz, bz2, zst, lz), 7z, rar, iso, cab, deb and rpm, and single
  compressed files (gz, xz, bz2, zst).
- **Shows** the archive as folders you walk through, with each file's type icon, size, type
  and when it was last changed. Click a heading, or use the sort button, to sort by it.
- **Finds** names anywhere in the archive (Ctrl+F).
- **Extract All** into a folder you choose. An archive with one thing at its top comes out
  as that thing; one with several gets a folder named after the archive.
- **Extract Selected** takes out only the rows you selected, keeping the folders they are in.
- **Adds** files to the folder shown in a zip, 7z or plain tar archive, with Add or by dropping
  them on it.
- **Makes** zip, tar.gz, tar.xz, tar.zst and 7z archives from files or a folder, or from files
  dropped on the window.
- **Never writes over** what is already there: a name that is taken gets a number after it.

It runs the archive tools the system already has (`zip`, `unzip`, `tar`, `7z`), so what it
can open depends on which of them are installed. The same code does Compress and Extract in
Rivet Files, whose right-click menu has Open in Rivet Vice for an archive.

## Keys

| Key | Does |
| --- | --- |
| Ctrl+O | Open an archive |
| Ctrl+N | Make a new archive of files |
| Ctrl+E | Extract everything |
| Ctrl+F | Find names in the archive (Escape closes it) |
| Ctrl+A | Select everything in the folder shown |
| Backspace, Alt+Up | Go up a folder |
| Escape | Clear the selection |
| Ctrl+M | Show or hide the menu bar |
| Ctrl+, | Preferences |
| Ctrl+Shift+P | Quick Actions |
| F1, Ctrl+? | Keyboard shortcuts |
| Ctrl+Q | Quit |
| Ctrl+click, Shift+click | Add to the selection, or select a run |

Every key but Ctrl+click and Shift+click can be changed on the Keyboard page in Preferences.

## With no window

```sh
rivet-vice --extract-here ARCHIVE…            # beside each archive
rivet-vice --extract-to FOLDER ARCHIVE…
rivet-vice --compress --format tar.gz FILE…   # prints where the archive is
```

## AI tools

AI assistants can use Rivet Vice to list what is in an archive, extract all or some of it, and make
a new one. The command is `rivet-vice mcp`, a tool server that speaks MCP over standard input and
output. Extracting never writes over a file. With Ask first on, which is the default, your AI app
asks you before it extracts or makes an archive.

`rivet-vice mcp --all` also offers the tools of your other Rivetsoft apps that have them. The AI
Tools page in Preferences has a switch for each tool and for Ask first, and it copies the lines your
AI app's settings need.

## Not yet

Adding to a compressed tar (tar.gz, tar.xz, tar.zst), deleting from an archive, opening a file
straight from an archive, archives with a password, and splitting an archive into parts.
