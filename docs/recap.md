# Rivet Recap

Rivet Recap records meetings on this computer and turns them into notes: what was said, who said
it, a summary with decisions and todos, saved as a note in a Rivet Notes vault. It never joins a
meeting, never sends anything into one, and never announces itself to the other people on the
call; telling them is up to the person recording. Program `rivet-recap`, folder
`apps/rivet-recap`. Held back from release. This page is the design, with the proofs that back it.

## What it is

- **A tray app.** A StatusNotifierItem with a menu, like Rivet Manager's, plus a small window
  for the meeting in progress and the list of past ones. It works with no Rivet Shell and no
  Riveting; on a desktop with neither it is still a whole app. A Rivet Shell plugin is optional:
  a recording light on the panel and `@recap` in the launcher.
- **No bot.** It records two tracks through PipeWire: the default microphone ("you") and the
  monitor of the default output ("everyone else"). The meeting app is never touched.
- **It notices meetings.** When an app opens a microphone (Zoom, Teams, Discord, a browser on
  Google Meet), Recap offers to record with a notification. The Rivet Calendar event happening
  now gives the meeting its title and the people invited.
- **Notes while it records.** The person types rough notes during the call, as in Granola.
  Afterwards the notes and the transcript become a summary with decisions and todos.
- **Providers are adapters.** Transcription is local whisper.cpp or a service (any
  OpenAI-compatible `/audio/transcriptions`, Deepgram, AssemblyAI, ElevenLabs Scribe).
  Summaries go through Riveting's provider layer, not a second one.
- **People.** The two tracks separate you from them. Speaker separation splits the others' track
  into Speaker 1, 2, 3; names come from the calendar's invitees, from the model's guesses, and
  from the person's click. Voiceprints that recognize people next time are opt-in, kept on this
  computer, and listed with Delete.
- **Output** is a Markdown note in a `Meetings` folder of a Notes vault, with frontmatter
  Notes already reads and todos Notes already lists. Rivets read it like any other note.

## How it fits together

```mermaid
flowchart LR
  subgraph PipeWire
    MIC[Default microphone]
    MON[Default output's monitor]
    APPS[Other apps' streams]
  end
  subgraph rivet-capture
    REC[Recorder: two tracks]
    WATCH[Stream watcher]
  end
  subgraph rivet-recap
    TRAY[Tray and window]
    LIVE[Live transcript]
    PEOPLE[Speakers and names]
    SUM[Summary]
    OUT[Note writer]
  end
  MIC --> REC
  MON --> REC
  APPS --> WATCH --> TRAY
  CAL[(Rivet Calendar folders, rivet-cal)] --> TRAY
  REC --> LIVE
  REC --> TR[rivet-transcribe adapters]
  TR --> LIVE
  TR --> PEOPLE
  PEOPLE --> SUM
  SUM --> ENG[rivet-engine and rivet-team providers]
  SUM --> OUT --> VAULT[(Notes vault: Meetings/)]
```

One meeting goes through these states; each is shown in the window and the tray's tooltip.

```mermaid
stateDiagram-v2
  [*] --> Offered: an app opens a microphone
  [*] --> Recording: Record in the tray
  Offered --> Recording: Record
  Offered --> [*]: Not Now
  Recording --> Transcribing: Stop, or the meeting app lets go of the microphone
  Transcribing --> Naming: speakers found
  Naming --> Summarizing: names confirmed, or Skip
  Summarizing --> Saved: note written to the vault
  Transcribing --> Failed
  Summarizing --> Failed
  Failed --> Transcribing: Try Again
  Failed --> Summarizing: Try Again
```

## Crates: what is shared and what stays in the app

The rule from AGENTS.md holds: no app depends on another, and something a second app will want
goes in a crate.

| Piece | Where | Why there |
| --- | --- | --- |
| Recording PipeWire streams to files, the stream watcher, levels | **new `crates/rivet-capture`** | Rivet Snip (sound with a screen recording), Riveting (talking to a Rivet) and Cinema's visualizer are the likely next users. It runs PipeWire's own `pw-record` and `pw-dump`, so it doesn't link PipeWire and a build needs no PipeWire headers. The `pipewire` crate stays an option if a later step needs the graph directly. |
| Transcription adapters, the transcript format, model downloads | **new `crates/rivet-transcribe`** | Riveting voice messages, Notes dictation and Mail voice notes would reuse it. HTTP through `curl`, like `rivet-accounts::http`; keys in the keyring through `rivet-xdg::keyring`. |
| Tray icon (StatusNotifierItem and its menu) | **lifted from `apps/rivet-manager/src/tray.rs` into `rivet-xdg::tray`** (behind the `portal` feature, which already brings zbus) | Manager and Recap both need it; today it is written into Manager. |
| Notification buttons ("Record", "Not Now") | **`rivet-xdg::notify`**, which today has a click but no actions | Any app asking a yes or no from the background. |
| Summaries: providers, models, keys | **`rivet-engine`** and `rivet-team`'s `providers` and `services` modules (without its `team` feature, as Notes takes only `memory`) | Riveting's one provider stack. See [Summaries](#summaries). |
| An OpenAI-compatible model server (Ollama, llama.cpp, vLLM) as an OpenCode service | **`rivet-engine`** (`SERVICES`) and `rivet-team::services` | Today OpenCode reaches OpenRouter only. Adding a server by its address gives Riveting the same models. |
| Calendar: the event happening now, its invitees | **`rivet-cal`**: `Store::occurrences` and the `ATTENDEE` and `ORGANIZER` lines in `Event::comp`, plus a small `Event::attendees()` helper | Calendar's own event editor will want the helper too. |
| Notes' vaults and todo tags | **a `rivet-notes vaults --json` command** | Recap may not read Notes' settings file itself ("an app may read another's file only through code that owns the format"); Notes owns it and prints it. |
| Speaker separation and voiceprints | `apps/rivet-recap` (`src/speakers.rs`), behind a `speakers` feature | Only Recap needs it, and it is the heavy dependency (see [Licenses](#licenses-and-dependencies)). It moves to a crate when a second app wants it. |
| The window, meeting list, live note, the review, the note writer, settings | `apps/rivet-recap` | App-only. |
| Shell plugin | `rivet-recap shell-plugin`, `apps/rivet-recap/data/plugin/` | The usual pattern (PLUGINS.md). |

### rivet-capture

```rust
/// One track being recorded: the default microphone, the default output's monitor, or one node.
pub enum Source { Microphone, OutputMonitor, Node(u32) }

pub struct Track { pub name: String, pub source: Source }

/// Records tracks on one PipeWire loop, so they share one clock and stay in step.
pub struct Recorder { /* … */ }
impl Recorder {
    pub fn start(dir: &Path, tracks: &[Track], rate: u32) -> Result<Recorder, Error>;
    /// Peak and loudness of each track over the last 100 ms, for the meters.
    pub fn levels(&self) -> Vec<Level>;
    /// Sound from `at` onwards that the live transcript hasn't had yet.
    pub fn take_since(&self, track: usize, at: Duration) -> Vec<f32>;
    pub fn stop(self) -> Result<Vec<PathBuf>, Error>;
}

/// An app's stream as PipeWire describes it.
pub struct Stream { pub id: u32, pub app: String, pub binary: String, pub pid: u32, pub title: String, pub input: bool }

/// Calls back as other apps open and close microphones (and outputs).
pub fn watch(on: impl FnMut(StreamEvent) + Send + 'static) -> Watcher;
```

Each track is written as 16 kHz mono 16-bit WAV (what whisper.cpp and every service take), with
the header's sizes rewritten every 5 seconds, so a crash or a power cut loses at most 5 seconds.
An hour is about 115 MB per track; see [Data and files](#data-and-files) for what is kept.

### rivet-transcribe: the adapter

```rust
pub trait Transcriber: Send + Sync {
    /// `whisper-local`, `openai`, `deepgram`, `assemblyai`, `elevenlabs`.
    fn id(&self) -> &'static str;
    fn can(&self) -> Can;
    /// A whole file, on a thread of the caller's. `progress` gets 0.0 to 1.0.
    fn file(&self, audio: &Path, ask: &Ask, progress: &dyn Fn(f32)) -> Result<Transcript, Error>;
    /// A streaming session for the live view, for providers that have one.
    fn live(&self, ask: &Ask) -> Option<Result<Box<dyn Live>, Error>> { None }
}

pub struct Can {
    pub on_this_computer: bool,
    pub speakers: bool,              // labels speakers itself
    pub streaming: bool,
    pub word_times: bool,
    pub biggest_upload: Option<u64>, // bytes; longer audio is cut at pauses
}

pub struct Ask { pub language: Option<String>, pub speakers: Option<u32>, pub words: Vec<String> /* names, jargon */ }

pub struct Transcript { pub language: String, pub segments: Vec<Segment> }
pub struct Segment {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
    pub speaker: Option<String>, // the provider's own label ("A", "speaker_0"); named later
    pub words: Vec<Word>,
}

pub enum Error {
    NeedsKey,                    // shown as the secure key form
    KeyRefused,
    OutOfCredit,
    Offline,
    ProgramMissing(&'static str),
    ModelMissing { name: String, bytes: u64 },
    Service(String),             // the service's own words, after a plain sentence
}
```

`Live` takes chunks of samples and returns finished segments. Every provider gets a live view:
one with `streaming` streams, the rest are sent the last stretch of speech every 20 to 30
seconds, cut at a pause. After the meeting each track goes through `file` once more with the
better model, and that transcript replaces the live one.

| Adapter | How | Speakers | Notes |
| --- | --- | --- | --- |
| **whisper.cpp** (default) | Runs `whisper-cli` from the distro's whisper.cpp package (Arch has 1.9.5, Fedora 1.8.3), or a path set in Preferences, asking for JSON output with times. | No, so [speaker separation on this computer](#people) | Models (`ggml-*.bin`) are downloaded by Recap on request from the whisper.cpp model repository, showing the size first, checked against a pinned SHA-256, into `~/.local/share/rivet-recap/models`. No C++ in our build. |
| **OpenAI-compatible** | `POST {base}/audio/transcriptions` with `model`, `response_format=verbose_json`, segment times. One adapter for OpenAI, Groq and self-hosted servers (faster-whisper-server, Speaches, LocalAI, whisper.cpp's own server). | No | Uploads are capped by the service (OpenAI: 25 MB), so audio is cut at pauses into pieces under the cap. |
| **Deepgram** | Pre-recorded `/v1/listen` with `diarize=true` and `utterances=true`; streaming over its WebSocket later. | Yes | |
| **AssemblyAI** | Upload, then a transcript job with `speaker_labels`, polled; streaming later. | Yes | |
| **ElevenLabs Scribe** | `/v1/speech-to-text` with `diarize`. | Yes | |

Keys for services go through the same secure form Riveting uses and into the keyring, never on a
command line (curl reads them on standard input, as `rivet-team::services` does).

Streaming services need a WebSocket client and curl is no help there, so streaming is a later
step with one small dependency (`tungstenite`). Chunked live transcripts cover every provider
until then.

### Summaries

A summary is one turn of a `rivet-engine` session with no tools: the transcript with names, the
person's notes, the meeting's title, time and invitees, and instructions to answer in a fixed
Markdown shape (Summary, Decisions, Todos with an owner and a date when one was said, Open
questions). The person picks the provider and model with the same picker and list Riveting has
(`rivet-team::providers`); the default is Riveting's default provider.

What exists today, read from the code: Riveting's providers are the `claude`, `codex`, `grok`
and `opencode` commands, and OpenCode reaches one model service, OpenRouter
(`rivet_engine::SERVICES`). There is no plain OpenAI-compatible endpoint, so a local Ollama can't
be chosen yet. The fix belongs in `rivet-engine`: an **OpenAI-compatible server** service for
OpenCode, named by its address (and a key when the server wants one), whose models come from its
`/v1/models` list. Riveting gets it at the same time, and there is still one provider stack.

Two things a meeting adds:

- **Length.** An hour is about 9,000 words, 12,000 tokens. Local models often run with a small
  context (Ollama's default is a few thousand tokens, and it cuts the rest without saying so), so
  Recap asks for the context it needs where the service lets it, and otherwise summarizes in
  parts: each 15 minutes on its own, then the parts together.
- **Names.** The summary is made after the speakers are named, so todos say "Sam" and not
  "Speaker 2". When naming is skipped it uses the labels, and the note can be fixed by hand.

## People

1. **You and them.** The microphone track is you; the monitor track is everyone else. Your name
   comes from your account's full name, changeable in Preferences.
2. **Who among them.** The monitor track is split into speakers: by the transcription service
   when it does that (Deepgram, AssemblyAI, ElevenLabs), else on this computer through
   sherpa-onnx (a pyannote segmentation model and a speaker embedding model). When the calendar
   event lists invitees, their number minus you is passed in as the number of speakers. The
   proof below shows why: left to guess, it found 5 speakers where there were 4; told, it found 4.
3. **Names.**
   - **Candidates**: the event's invitees (`ATTENDEE` with its `CN`, else the address), minus you.
   - **Guesses**: the model reads the transcript for cues ("Thanks, Sam", "Kit, can you…") and
     suggests a name per speaker, with the line that suggested it.
   - **The person confirms** each with one click on the naming step: a speaker's first lines, a
     play button for a few seconds of them, the guess, and the candidates as buttons. Nothing is
     named without that click, except by a voiceprint the person saved.
   - **Voiceprints** (opt-in, off by default): after naming, "Recognize this voice next time"
     saves a speaker embedding (512 numbers) for Sam in `~/.local/share/rivet-recap/voices/`.
     In the next meeting, a speaker close enough to a saved voice is named in advance (still
     shown, and changeable). Preferences → People lists every saved voice with when it was made
     and from which meeting, with **Delete** on each and **Delete All Voices**. Voices never leave
     the computer and are never synced to Burrow Bubble.

**Biometric laws.** A voiceprint is biometric data in some places: Illinois' BIPA and Texas' and
Washington's laws require notice and consent before making one, and the GDPR treats it as
special-category data. So voiceprints are off until turned on, each is made by a deliberate click
per person, saving one asks the person to confirm the other person agreed, and Delete is always
one click away. This is a product choice, not legal advice, and the docs should say so.

**Echo.** Without headphones the microphone also hears the others from the speakers, so the
"you" track repeats them. Recap drops "you" segments that overlap a monitor segment in time and
say nearly the same words, and suggests headphones the first time that happens.

## Noticing a meeting

`rivet-capture::watch` follows PipeWire's streams. An input stream that isn't Recap's own and
isn't capturing an output is an app using a microphone. Once it has stayed open for 5 seconds
(apps open the microphone briefly to test it), Recap shows:

> **Record this meeting?**
> Zoom is using the microphone. Recap records you and the call on this computer.
> [Record] [Not Now]

What the stream says decides the wording:

- `application.name` and `application.process.binary` name the app (Zoom, Teams, Discord,
  Slack, Signal, Element, a browser).
- A browser tab: Firefox puts the tab's title in the stream's `media.name` (proved below:
  "Weekly sync - Google Meet"), so Recap can say "Google Meet in Firefox" and use the title. For
  a browser that doesn't, it names the browser.
- The calendar: an event happening now (from 10 minutes before its start to its end) gives the
  title and invitees. With none, the title is the tab's or the app's, with the time.

Preferences → Recording has **Ask when an app uses the microphone** (on), a list of apps never
asked about (the notification's menu adds one), and **Stop when the meeting app lets go of the
microphone** (on: Recap stops 60 seconds after, and says so). Recording never starts without a
click; there is no automatic recording.

Later, as a choice per meeting: record only the meeting app's own sound (its output stream, a
`Source::Node`) instead of the whole output, which leaves out music and notification sounds. Not
proved yet.

## Data and files

```
~/.config/rivet-recap/settings             key=value, like every app's
~/.local/share/rivet-recap/
  meetings/2026-12-07-1400-weekly-sync/
    meeting                                 key=value: title, start, end, app, event uid, vault, note path, state
    you.wav, others.wav                     while it's being processed, or kept (see below)
    transcript.json                         segments: track, speaker label, name, start, end, text
    notes.md                                what the person typed during the call
  models/ggml-base.en.bin …                 downloaded models
  voices/<name>.voice                       saved voiceprints (opt-in)
```

The meeting folder is Recap's working copy; the note in the vault is the result. Deleting a
meeting in Recap removes its folder and leaves the note alone.

**Audio after the summary.** A setting: **Delete the audio once the note is saved** (the
default), or **Keep the audio**, which keeps it beside the meeting as Opus (about 11 MB an hour
per track when `ffmpeg` is installed, otherwise as WAV).

### The note

`Meetings/2026-12-07 Weekly sync.md` in the chosen vault (the folder is made if there isn't one):

```markdown
---
title: Weekly sync
created: 2026-12-07 14:00
date: 2026-12-07
duration: 42 min
attendees: [Aaron Mazade, Sam Ortiz, Kit Lee]
tags: [meeting]
app: Google Meet
---
## Summary

Two or three short paragraphs.

## Decisions

- Ship the beta on Friday.

## Todos

- [ ] Sam: send the pricing draft to legal #task due:2026-12-10
- [ ] Aaron: book the room for the demo #task

## Open questions

- Who owns the migration?

## My notes

What was typed during the call, as typed.

## Transcript

**Sam Ortiz** 00:01:12
Morning. Let's start with the beta.

**Aaron Mazade** 00:01:20
Sure.
```

Why this shape, checked against Notes:

- `title` and `created` are the properties Notes uses for the heading and the dates (and keeps
  out of the property list); `date` shows as a Date property, `attendees` as a List, `tags` as
  Tags. Nested values are avoided, since Notes shows those read-only.
- Todos are Markdown `- [ ]` items, so every Notes view counts them. They carry Notes' todo tag
  (`#task` unless the person changed it; Recap gets it from `rivet-notes vaults --json`) and
  `due:` when a date was said, which makes them super todos: on the Todos page, on its board and
  in the Notes panel item. Notes has no assignee, so the owner leads the line.
- People are plain names, not `[[links]]`, so no empty notes are made for them; linking to
  people's notes can be a setting later.
- Rivets read the note like any other through Notes' MCP tools (`rivet-notes mcp`).

Recap writes the note once, when the summary is ready, and never rewrites it: the person may
already be editing it. **Make Summary Again** writes a second note beside it.

## Settings

Preferences, drawn with `rivet-look::prefs` like Calendar's and Bookmarks':

| Page | Settings |
| --- | --- |
| Recording | Ask when an app uses the microphone; apps never asked about; stop when the meeting app lets go of the microphone; microphone and output (Default follows the system); recording light in the tray |
| Transcription | Provider; model (with its size and Download); language (Detect, or one); words to listen for (names, product words) |
| Summaries | Provider and model (Riveting's list); what to include (decisions, todos, open questions) |
| People | Your name; separate speakers on this computer; recognize voices (off), and the saved voices with Delete |
| Notes | Vault; folder (`Meetings`); keep or delete the audio after the note is saved |
| Privacy | The recording notice, shown again on request; Delete All Meetings |

Setting keys (`ask_on_microphone=true`, `transcriber=whisper-local`, `live_model=base.en`,
`final_model=small.en`, `summary_model=`, `vault=`, `folder=Meetings`, `keep_audio=false`,
`voices=false`…) follow the usual file: unknown keys are skipped, so a newer file still loads.

## The tray and the window

The tray icon is a speech bubble with a meeting's notes in it, drawn in the panel's ink (light
on a dark panel, dark on a light one; Recap checks the desktop's colors every 10 seconds). While
recording it carries a red dot, cut clear of the bubble, and its tooltip says "Recording Weekly
sync, 12 minutes". While the last meeting is being transcribed, dots take the place of the
bubble's lines. The three pictures are symbolic icons in `data/` (`rivet-recap-symbolic.svg`,
`-recording-symbolic.svg`, `-transcribing-symbolic.svg`), installed into the icon theme by
`--install-desktop-entry`; `rivet-recap --tray-icons DIR` draws them at 16, 22 and 24 px on a
light and a dark panel for checks.

```
Tray menu, idle                     Tray menu, recording
┌─────────────────────────┐         ┌──────────────────────────────┐
│ Record                  │         │ Recording Weekly sync        │
│ Open Rivet Recap        │         │ Stop Recording               │
│ ─────────────────────── │         │ Open Rivet Recap             │
│ Quit                    │         │ ──────────────────────────── │
└─────────────────────────┘         │ Quit                         │
                                    └──────────────────────────────┘
```

The window is laid out like Rivet Calendar's. The toolbar has the sidebar's switch at the left,
and Record (or the recording's clock and Stop) and the menu at the right; the menu holds
Preferences (Ctrl+,), as in the other apps. The sidebar starts with **Record a Meeting** (the
meeting recording, while there is one), then the meetings kept, under Today, Yesterday and
their dates, each with its time, length and where it is: Recording, Transcribing (with how far),
Needs names, No transcript or Done. Ctrl+P finds a meeting by its title.

```
┌ Rivet Recap ───────────────────────────────────────────────────────────┐
│ ◧                                                   ● 12:04  Stop   ≡  │
├──────────────────────┬─────────────────────────────────────────────────┤
│ ● Planning           │ Planning                                        │
│   Recording · 12:04  │ ● Recording · 12:04 · started at 16:00          │
│ MEETINGS             │ ┌ SOUND ──────────────────────────────────────┐ │
│ Today                │ │ You     ▬▬▬▬▬▬▬▬▬───────────|──────          │ │
│  Planning  Recording │ │ Others  ▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬───────|            │ │
│  Weekly sync    Done │ └─────────────────────────────────────────────┘ │
│  Design review       │ ┌ NOTES ──────────────┐ ┌ TRANSCRIPT ─────────┐ │
│      Transcribing 60%│ │ - beta friday?      │ │ Others 11:40        │ │
│ Friday 4 December    │ │ - legal: pricing    │ │ Let's start with…   │ │
│  Call with Sam  Done │ └─────────────────────┘ └─────────────────────┘ │
└──────────────────────┴─────────────────────────────────────────────────┘
```

A meeting kept opens on its own page: its title, which a click renames in place (F2 too; the
folder and a note already written keep their names), its day, length and where it is, who spoke,
the notes typed (still editable) and the transcript, with a bar while it's being made.
**Open in Rivet Notes** opens the note (`rivet-notes VAULT --note PATH`) and shows only when
Notes is installed and the note was written. **Show in Files** opens the meeting's folder in the
file manager chosen for folders, else Rivet Files, else one filed as a file manager: plain
`xdg-open` hands a folder to the first app that lists folders away from GNOME and KDE, which can
be Rivet Edit. When the note couldn't be written for want of a vault, the page says so with
**Choose a Vault…**.

After **Stop**, the meeting's page shows Transcribing and how far it is, then the naming step:

```
┌ Who spoke? ────────────────────────────────────────────────────────────┐
│ Speaker 1  ▶  "Morning. Let's start with the beta."                    │
│            Guess: Sam Ortiz ("Thanks, Sam")                            │
│            [Sam Ortiz] [Kit Lee] [Someone Else…]                       │
│            ☐ Recognize this voice next time                            │
│ Speaker 2  ▶  "Can we keep the old export?"                            │
│            [Sam Ortiz] [Kit Lee] [Someone Else…]                       │
│                                                [Skip]  [Make Summary]  │
└────────────────────────────────────────────────────────────────────────┘
```

Preferences' Notes page picks the vault from the ones Rivet Notes knows (`rivet-notes vaults
--json`, the one open in Notes first and chosen until another is), or any folder through the
desktop's folder picker (Choose Folder…).

### Words

Written with the rivet-copy skill. "Meeting" is the thing, "recording" the act, "note" the
result, "todo" the checkbox item.

| Where | Text |
| --- | --- |
| First recording | **Before you record** / Recording laws differ by place, and some require everyone on the call to agree. Tell the people on the call that you're recording. / [Copy a Notice] [Record] |
| Copy a Notice copies | "I'm recording this call on my computer to take notes. Tell me if you'd rather I didn't." |
| Notification | **Record this meeting?** / Zoom is using the microphone. Recap records you and the call on this computer. / [Record] [Not Now] |
| Stopped by the app | Zoom stopped using the microphone, so Recap stopped recording. |
| Voices toggle | Recognize people by their voice in later meetings. Voices stay on this computer. |
| Save a voice | **Save Sam's voice?** / Save it only if Sam agreed to be recognized by voice. / [Save Voice] [Don't Save] |
| Delete all voices | **Delete All Voices?** / Every saved voice is deleted. Meetings and notes stay. / [Delete Voices] [Keep Them] |
| Keep audio toggle | Keep each meeting's audio after its note is saved. |
| A service is chosen | The audio is sent to Deepgram to be transcribed. |
| Empty list | Meetings you record show up here. |

## Privacy and consent

- Recap sends nothing into a meeting and shows nothing to its other people. The only signs are
  on this computer: the tray's red dot, the window, and the Shell plugin's light.
- Before the first recording, the notice above, once; it is in Preferences → Privacy after.
- By default nothing leaves the computer: whisper.cpp transcribes here, and a summary goes where
  the chosen model runs (a local Ollama keeps it here too). Choosing a service says, on the same
  line, that the audio is sent to it.
- Audio is deleted once the note is saved, unless the person keeps it.
- Voiceprints: opt-in per person, with confirmed consent, on this computer only, Delete on each.
- Meetings are not synced to Burrow Bubble; the note is, if its vault is.

## When things go wrong

Each has one sentence and one action, shown on Now and in Meetings.

| What happens | What Recap does |
| --- | --- |
| No microphone (seen on a test box with no input: PipeWire answers "no target node available") | Records the others only and says "No microphone found. Recording the call's sound only." |
| No sound from the output for the first 2 minutes | "Nothing from the call yet. Check that the meeting plays through Built-in Audio." with the output picker. |
| The output changes during the call (a Bluetooth headset switching to its call profile) | Follows the new default output and marks the gap in the transcript. To be checked with a headset during the build. |
| Recap or the computer stops mid-meeting | The WAV files are whole to the last 5 seconds; on start, Recap lists the meeting as "Stopped early" with Transcribe. |
| whisper-cli not installed | "Install whisper-cpp to transcribe on this computer, or choose a service." with a button to Preferences. |
| Model not downloaded | Asks before the first meeting, with the size. |
| Service key missing, refused or out of credit | The key form, or the service's words after a plain sentence. The audio waits, and Try Again sends it again. |
| Offline | Waits and tries again when the network is back; local whisper.cpp keeps working. |
| The summary model's context is too small | Summarizes in parts. |
| The vault folder is gone or read-only | Keeps the note in the meeting folder and says where to choose a vault. |
| Silence or noise transcribed as words (seen: noise became "(dramatic music)") | Skips stretches below a loudness floor before transcribing them, and drops bracketed sound tags from the note. |
| Two apps with microphones at once | Offers once; one recording at a time. |

## Proofs

Throwaway programs, run on 2026-12-07 on a Dell Latitude (i7-6600U, Fedora 45) and a ThinkCentre
(i5-7500T, CachyOS). None of their code goes into the repo.

| Proof | Result |
| --- | --- |
| **Two tracks at once** | A 100-line Rust program on the `pipewire` crate 0.10 opened two capture streams on one loop (the default source, and `stream.capture.sink=true` for the default output's monitor) and wrote two WAV files while a speech clip played. Both tracks recorded 14.9 s, and the monitor track transcribed word for word. Two `pw-record` processes did the same. The app records through `pw-record` (see [Licenses](#licenses-and-dependencies)), which the same check confirmed. |
| **Muted speakers** | The monitor is taken before the output's volume: with the output muted at 0%, the monitor track still held the clip at full level. Recording needs no audible speakers. |
| **Sessions** | GNOME on Fedora 45 (PipeWire 1.6.9) and on CachyOS (PipeWire 1.6.12), and inside a Softcore session (`softcore --headless --spawn`, `XDG_CURRENT_DESKTOP=softcore`): the same result. PipeWire runs per user, not per compositor, so niri, Hyprland and Sway are the same case. KDE wasn't installed on either machine and was not tried. |
| **Which app** | Firefox opening a microphone on a page titled "Weekly sync - Google Meet": the stream had `application.name=Firefox`, `application.process.binary=firefox`, its pid, and `media.name=Weekly sync - Google Meet`, the tab's title. Recap's own streams carry their `application.name` and `media.name` ("Recap: you"). Chromium wouldn't start from the test shell, so its streams are unchecked. |
| **whisper.cpp** | v1.9.6 built from its own source with AVX2 (a 5.6 MB static program), 4 threads, on 140 s of speech captured from the monitor. i7-6600U: base.en 21.8 s (0.16× real time), small.en 58.8 s (0.42×). i5-7500T: base.en 10.2 s (0.07×), small.en 28.2 s (0.20×), large-v3-turbo q5_0 127.5 s (0.91×). So an hour of one track takes about 4 to 10 minutes with base.en and 12 to 25 with small.en on these CPUs; turbo is too slow on 4 cores to be the default. |
| **Speaker separation** | The `sherpa-onnx` crate 2.0.3 (k2-fsa's own bindings, Apache-2.0, released 2026-11-22) with pyannote segmentation 3.0 (6 MB, MIT) and 3D-Speaker CAM++ English embeddings (30 MB): a 57 s four-speaker test clip separated in 3.5 s (i5-7500T) and 7.8 s (i7-6600U), 0.06 to 0.14× real time. Told there were 4 speakers it found 4; left to guess it found 5. 140 s of one speaker gave 1. The program is 38 MB with onnxruntime linked in; it built in 23 s. |
| **Voiceprints** | Embeddings of one speaker from two halves of the clip scored 0.78 to 0.82 (cosine); different speakers scored 0.07 to 0.52. A threshold near 0.65 separates them on this clip; the build tunes it on more voices. |

## Licenses and dependencies

Recap is written from scratch; libraries are used through their licenses, and none of their
source is copied in.

| Dependency | License | Notes |
| --- | --- | --- |
| PipeWire's `pw-record` and `pw-dump` | PipeWire is MIT | Run as programs, not linked. Recap says so when they aren't installed. The `pipewire` crate (MIT, already in `Cargo.lock` through Softcore) is the fallback if a later step needs the graph directly. |
| whisper.cpp | MIT | Run as a program, not linked. Whisper's model weights are MIT. |
| `sherpa-onnx` crate and library | Apache-2.0 | Its build script downloads a prebuilt static library from k2-fsa's GitHub releases; offline builds (Flatpak) point `SHERPA_ONNX_ARCHIVE_DIR` at a vendored copy. Adds about 35 MB to the program. |
| onnxruntime (inside sherpa-onnx) | MIT | |
| pyannote segmentation 3.0 | MIT (checked in the model's LICENSE file) | Downloaded on first use, not shipped. |
| 3D-Speaker CAM++ embeddings | Apache-2.0 on the model card of `iic/speech_campplus_sv_zh-cn_16k-common`, trained on a Chinese speaker set of about 200,000 speakers | This is the model a voiceprint download uses. The English weights `speech_campplus_sv_en_voxceleb_16k` are not used: they are trained on VoxCeleb, whose metadata is CC BY-SA 4.0 and whose audio is celebrity speech from YouTube, no longer distributed by the dataset site. An Apache-2.0 claim on those weights is the toolkit's license, not a clear grant to download them into a desktop app. |
| Deepgram, AssemblyAI, ElevenLabs, OpenAI | Their terms | Reached over HTTP with the person's own key; no SDKs. |

## Build plan

Five pull requests, each shippable on its own. Recap is held from release (`HOLD=1`) until the
fourth. Each adds its changelog fragment and screenshot hooks (`RIVET_RECAP_*`).

1. **Recording.** `crates/rivet-capture` (recorder, levels), the tray lifted into
   `rivet-xdg::tray` with Manager moved onto it, and `apps/rivet-recap`: tray, Record and Stop,
   the Now page with meters and My notes, the Meetings list, crash-safe files, the first-recording
   notice, Preferences → Recording. Useful alone as a two-track recorder.
2. **Transcripts.** `crates/rivet-transcribe` with the whisper.cpp and OpenAI-compatible
   adapters, model downloads, the live transcript in chunks, the full pass after Stop, echo
   removal. Preferences → Transcription.
3. **Notes.** Summaries through `rivet-engine` with the OpenAI-compatible server service added
   there (Riveting gains it too), summarizing in parts, `rivet-notes vaults --json`, the note
   writer, keeping or deleting audio. Preferences → Summaries and Notes.
4. **Meetings and people.** The stream watcher and the notification with buttons
   (`rivet-xdg::notify` actions), the calendar event and its invitees (`rivet-cal`), stopping when
   the app lets go, speaker separation through sherpa-onnx, the naming step with the model's
   guesses, opt-in voiceprints with Delete. Preferences → People and Privacy.
5. **Services and the shell.** Deepgram, AssemblyAI and ElevenLabs adapters with their own
   speaker labels, streaming live transcripts, the Rivet Shell plugin (recording light,
   `@recap`), and the README and site listing once real screenshots exist.

## Open questions for Aaron

Each has a recommendation, and the build can start on them as they stand.

1. **Audio after the note is saved: delete or keep by default?** Recommend delete, with Keep the
   audio as a setting: less to leak, less disk, and the transcript is the record.
2. **Default transcription: on this computer or a service?** Recommend on this computer
   (whisper.cpp, base.en live and small.en for the final pass), so nothing leaves the machine
   unless the person picks a service.
3. **Speaker separation on this computer: built into the app (about 35 MB more) or a separate
   download?** Recommend built in, behind a feature the release build turns on, with its models
   (36 MB) downloaded on first use.
4. **Ollama and other OpenAI-compatible servers: add them to rivet-engine for both Recap and
   Riveting?** Recommend yes. It is the only way to reach them without a second provider stack,
   and Riveting's model picker gains them too.
5. **whisper.cpp where the distro has no package: ask people to install it, or publish our own
   `whisper-cli` build with Rivet's releases?** Recommend asking for now (Arch and Fedora package
   it), and publishing our own build only if testers on Debian or Ubuntu need it.
