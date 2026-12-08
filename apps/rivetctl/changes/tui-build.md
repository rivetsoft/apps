- **Build from source in the full-screen list.** b builds the selected app from `main`, and
  Space marks several to build in a row, held and unreleased apps too (h shows them). The new
  menu (m) has Build from Source beside the other actions. While it builds, the screen follows
  cargo: what it's compiling, how many crates of how many, which app of how many and the time so
  far, over a log that scrolls. Esc stops the build and leaves what was installed as it was. A
  failed build shows cargo's error, keeps the whole log (l opens it), and when the build stopped
  for missing development files, a C compiler or pkg-config, the command that installs them on
  your system. It's the same build as `rivetctl build`, under the same lock as Rivet Manager.
