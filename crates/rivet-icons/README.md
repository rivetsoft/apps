# Rivet Icons

<!-- copy:lead -->
**Your icons, but they match.** Draws an icon theme from your installed apps on matching tiles, with folders and file types, in your desktop's colors. Works on any freedesktop desktop.
<!-- /copy:lead -->

**Alpha** ([every version](https://rivetsoft.org/releases/?app=rivet-icons)).

![Rivet Icons in Rivet Terminal](../../docs/screenshots/rivet-icons-terminal-wide.png)

```sh
rivet-icons install --use    # draw the theme and make it the desktop's
rivet-icons follow --use     # draw it again when colors or apps change
rivet-icons remove
```

Rivet Shell draws the same theme by itself, from the same choices, so with the Shell you only
need this program for scripts or another desktop. Every option is in
[docs/dynamic-icons.md](../../docs/dynamic-icons.md), with how it sits beside the Shell and the
Arch package.

## Installing it

Rivet Manager lists it under Utilities, and so does `rivet-tui` (`rivet-tui install rivet-icons`). Or
download it from its [releases](https://github.com/rivetsoft/apps/releases). From source:
`cargo build --release -p rivet-icons`.

## License

MIT or Apache-2.0.
