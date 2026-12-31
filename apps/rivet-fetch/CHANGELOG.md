# Changelog

## 0.2.1

- **Rivetsoft's apps.** Its list of modules now names Rivetsoft's apps that way.

## 0.2.0

Shows off your computer in six more languages, and knows far more about it on FreeBSD.

- **Rivet Fetch speaks Spanish, German, French, Brazilian Portuguese, Japanese and Simplified Chinese.** It follows your system's language (`LANG`): the labels, uptime, battery and screen words, sizes with your language's decimal comma, `--help` and its errors. Anything not translated yet stays English. The first translations were drafted by machine and are waiting for native speakers to review them.
- `--help` and `--list-modules` say color instead of colour.
- **A Modern icon.** Packages now install its cleaner Modern icon. The Retro one is still in `data/`.
- On FreeBSD, Rivet Fetch shows the host, uptime, packages, processor, graphics card, memory, swap, disk, battery and terminal, not just the system and kernel.

## 0.1.1

- A `rivet-memory` module shows the memory each running Rivet app uses, largest first.

## 0.1.0

- **rivetfetch, a new program**: this computer at a glance in the terminal, beside Rivet the
  mascot, in the desktop's accent. It shows the essentials by default; screens, theme, disk,
  battery and the Rivet apps installed are there to add.
- Choose what to show and in what order with `--modules`, and the picture with `--logo`
  (`mascot`, `none` or a fastfetch logo file), on the command line or in
  `~/.config/rivet-fetch/settings`.
