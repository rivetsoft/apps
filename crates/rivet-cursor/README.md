# Rivet Cursors

<!-- copy:lead -->
**Get the point. In four styles.** Installs Rivetsoft's Modern, Retro, Glass and Beige pointers, and any a plugin adds, as cursor themes your desktop and its apps can use.
<!-- /copy:lead -->

**Alpha** ([every version](https://rivetsoft.org/releases/?app=rivet-cursors)).

![Rivet Cursors in Rivet Terminal](../../docs/screenshots/rivet-cursors-wide.png)

```sh
rivet-cursors install    # Rivetsoft's four themes, in ~/.local/share/icons
rivet-cursors list
rivet-cursors remove
```

Then pick one in your desktop's settings. Removing the program leaves installed themes in place,
so run `rivet-cursors remove` first to take them away too. Softcore installs the same four
themes itself. Every option is in [docs/cursors.md](../../docs/cursors.md), with how it sits
beside Softcore and the Arch package.

## Installing it

Rivet Manager lists it under Utilities, and so does `rivet-tui` (`rivet-tui install rivet-cursors`). Or
download it from its [releases](https://github.com/rivetsoft/apps/releases). From source:
`cargo build --release -p rivet-cursor`.

## License

MIT or Apache-2.0.
