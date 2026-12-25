# Finding files from the launcher

Rivet Shell's launcher finds files by their names and by what's in them. The work is done by
`crates/rivet-search`, a crate with no interface, and a helper process the shell starts.

## The shape of it

```mermaid
flowchart LR
  launcher[Launcher] -->|words typed| finder[find.rs]
  finder -->|"q 7 budget (stdin)"| helper["rivet-shell index (helper process)"]
  helper -->|"one JSON line (stdout)"| finder
  helper --> index[("~/.cache/rivet-search/index")]
  helper -->|inotify| folders[Documents, Desktop, Downloads, vaults, added folders]
  settings[Settings, Launcher, Files] -->|reads| status[("status")]
  helper --> status
```

- **The crate** (`rivet-search`) holds everything: which files are indexed (`walk`), their text
  (`extract`), the index on disk (`store`, `fold`), following changes (`watch`), staying out of
  the way (`budget`), the indexing loop (`index`), answering (`query`), the helper's main
  (`serve`) and the side that asks (`Client`).
- **The helper** is a second copy of the program that asks: `rivet-shell index --root … `. The
  shell starts it (`src/find.rs`), sends it the launcher's words a line at a time and ends it
  when the setting goes off or the shell does. The helper ends by itself when its standard
  input closes, so it never outlives the shell.
- **Settings** reads the `status` file the helper writes, and Rebuild Index goes to the shell
  as `rivet-shell msg reindex`.

### Why a helper process, not a thread or a user service

- It parses files nobody vetted (PDFs through PDFium, zips of XML). A crash or a runaway
  allocation there must not take the desktop with it, and the index's pages are not the shell's
  memory. `rivet-doc` keeps PDFium out of Files and Reader's windows the same way.
- A systemd user service would need a unit installed and removed, and would not exist on FreeBSD
  or a distribution without systemd. A child of the shell needs nothing installed, starts and
  stops with the setting, and can't be left running after the session.
- A lock file in the index's folder keeps two helpers (two sessions) off one index: the second
  one ends, and its shell goes without file results rather than corrupting the first's.

Another app can use the same crate: `Client::start` with its own program and helper word, or
`rivet_search::serve` from a small program of its own, if the index should ever outlive the shell.

### Why not Files' search

Rivet Files' search (`model::spawn_search`) walks the folder being viewed and matches names as it
goes. It has no index and reads no contents, which is right for "in this folder" and too slow
for "anywhere I keep documents", so nothing of it is shared. The reverse is possible later:
Files could ask this index for "contents" results.

## What is indexed

The chosen folders: Documents, Desktop and Downloads (from `user-dirs.dirs`), Rivet Notes'
vaults, and the folders added in Settings. Under them, everything except:

- hidden files and folders (a leading dot), and symbolic links;
- whatever a `.gitignore` or `.ignore` file at or under a chosen folder leaves out, read as git
  reads them (the nearest file wins, `!` brings a file back), through the `ignore` crate's
  matcher. Rule files above a chosen folder don't count, so a `*` in a home folder's
  `.gitignore` doesn't empty the index;
- the folders left out in Settings;
- folders that are never indexed, even when chosen or under a chosen folder (`never`): `.ssh`,
  `.gnupg`, `.pki`, password stores and keyrings, browser and mail profiles (Firefox, Chromium
  and its relatives, Thunderbird), password managers' folders, cloud logins (`.aws`, `.kube`,
  `gcloud`), Flatpak and Snap apps' data, the trash and `~/.cache`; and any folder called `.ssh`,
  `.gnupg`, `.password-store` or `keyrings` wherever it is;
- files whose names say they are secrets (`secret_name`): private keys, `.pem`, `.kdbx`,
  `.gpg`, `.env` and the like. Not even their names are kept.

Text comes from plain text, Markdown and code (anything that reads as UTF-8 or UTF-16 with no
zero bytes, up to 2 MB of it), PDFs through `rivet-doc` when PDFium is installed (Rivet Reader's
copy; 400 pages or 8 seconds a file at most), and OpenDocument and Office files from the XML in
their zips (16 MB unpacked at most). Everything else is found by name. A file's folded text is
kept up to 256 kB.

A document whose parser ends the helper is noted before it is opened (`reading`), listed in
`skip` when the helper starts again, and found by name only from then on.

Nothing is sent anywhere: the crate has no network code, and its only output is the index file,
its status file and the answers on the helper's standard output.

## The index

One file, `~/.cache/rivet-search/index`: a 16-byte header, then records. A record is a file's
path, modification time and size, then its text folded for searching: lower case, with runs of
white space as one space. The capitals aren't lost: their places are kept beside the text (a
byte or two each), so a snippet shows the document's own capitals. A letter is lowered only when
its lower-case form is as long in UTF-8 and raises back to it, so the folded text has the
original's length letter for letter.

- A changed or removed file is a new record at the end; the older one is dead weight until it is
  a quarter of the file, when the live records are written to a new file that replaces the old
  one by a rename. The file is only ever appended to or replaced, so a crash loses at most the
  record being written, and a mapped file never shrinks under a reader.
- A query is a substring scan (`memchr`'s `memmem`) of the mapped file: every word must be in
  the name or the text. There is no word list, so part of a word matches, and so does Japanese
  or Chinese, which a tokenizer splitting on spaces would miss. Names with all the words come
  first, then texts with the words as typed, then the rest, newest first; twelve are returned.
- The size bound: once the live records pass 256 MB (`MAX_BYTES`), new files are indexed by name
  only, and the status says the index is full.

SQLite's FTS5 and tantivy were the alternatives. Both are large dependencies (SQLite also a C
build in every target, FreeBSD's cross-check included) for a corpus this size, where a scan of
the whole index takes tens of milliseconds.

## Following changes

On Linux, an inotify watch on every indexed folder (`IN_CLOSE_WRITE`, creates, deletes and
moves). Changes settle for a second and a half, then each folder that changed is listed again
and compared with the index. A changed `.gitignore`, or a lost event, walks everything again,
as does every six hours. When the system's limit on watches is reached, and on systems without
inotify (FreeBSD: kqueue would hold every folder open), everything is walked every ten minutes
instead, and compared by modification time and size.

## Staying out of the way

- The indexing thread is at nice 19 and, on Linux, the idle disk class (`ioprio_set`). On Linux
  those are per thread, so the thread that answers queries keeps its priority.
- After each file it rests for as long as the file took: half a core at most.
- It stops while the computer is on battery (`rivet_meter::battery`), and while the rest of the
  computer uses more than 35% of the whole processor, until that falls under 25%. Both are
  looked at every five seconds while there is work, never while idle.
- Idle, it sleeps in `poll` on the inotify descriptor: no timer wakes it but the six-hour walk.

`RIVET_SEARCH_BUDGET=off` turns the rests and pauses off, for measuring and for tests.

## Numbers

Measured on 2026-12-25 with a debug build (workspace `opt-level = 1`, dependencies at 2) on a
16-thread desktop, on a generated Documents folder: 10,000 files in 20 folders, 106 MB on disk
(5,000 Markdown and text files, 2,000 code and CSV files, 1,000 PDFs, 600 `.docx`, 400 `.odt`,
1,000 pictures and archives; 1 to 24 kB of text each), plus 300 files a `.gitignore` leaves
out, a hidden folder and a private key. The machine was busy with other builds throughout (load
average 35 to 60), so wall-clock times are upper bounds; processor time is the steadier figure.

| What | Result |
| --- | --- |
| First build, budget off | 29 s wall, 5.7 s of processor time |
| Files indexed | 10,001, of them 9,002 with text; the ignored, hidden and key files absent |
| Index on disk | 65.6 MB (about 62% of the corpus's size; 256 MB at most) |
| Helper's memory after the build | 22 MB resident; 86 MB after queries, 64 MB of it the mapped index, which is page cache |
| A query (full scan, 12 results) | 25 to 48 ms |
| Idle processor time | 0.000 s over 120 s |
| A new file is found | 1.7 s after it is written (1.5 s of that is the settling time) |
| With the budget on, on this busy machine | Paused as "busy" after the first file, as designed |

With the budget on and the computer otherwise idle, the rests make the first build take about
twice its processor time in wall-clock by design; that wasn't measured here, because the machine
was never idle. Seconds of processor time for 10,000 files,
and none when idle, is why finding files is on by default.

The corpus is `gen_corpus.py` and the measurement `bench.py`, both in
`crates/rivet-search/tests/measure/`:

```sh
python3 crates/rivet-search/tests/measure/gen_corpus.py /tmp/corpus/Documents 10000
RIVET_SEARCH_BUDGET=off python3 crates/rivet-search/tests/measure/bench.py target/debug/rivet-shell /tmp/corpus/Documents /tmp/index
```

## What it doesn't do yet

- Legacy `.doc`, `.xls` and `.ppt`, EPUB, and text in pictures (OCR).
- Unicode normalization: a name in decomposed form (from macOS) doesn't match composed typing.
- Results in Rivet Files. The index and the client are ready for it.
- Folders as results, and the launcher's grid: file results always show as a list.
