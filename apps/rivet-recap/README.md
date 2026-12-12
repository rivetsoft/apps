# Rivet Recap

> **Early alpha.** Rivet Recap is not ready for daily use: things are missing, change without
> notice, or break.

<!-- copy:lead -->
**Record the meeting. Pretend you were listening.** Records your microphone and what the computer plays as two tracks, with notes you type as it goes. It never joins the call, and transcripts are made on this computer unless you choose a service.
<!-- /copy:lead -->

**Status:** held back from release. Build it with `cargo build -p rivet-recap`. The design is in
[docs/recap.md](../../docs/recap.md).

Open the window with `rivet-recap`. The tray (`rivet-recap --tray`) records, and starts when you
log in when that's on in Preferences. `rivet-recap record` and `rivet-recap stop` do the same
from a terminal. On Rivet Shell, the Recap plugin is a recording light on the panel, and
`@recap` in the launcher.

Transcription is whisper.cpp on this computer, unless you choose OpenAI, Deepgram, AssemblyAI
or ElevenLabs in Preferences. Choosing one sends the audio to that service.

Recording needs PipeWire's tools (`pw-record` and `pw-dump`): `pipewire-utils` on Fedora,
`pipewire` on Arch.
